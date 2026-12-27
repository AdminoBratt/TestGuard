//! Asks git which test and protected files changed since the base branch, and reads both
//! versions, plus testguard's own config.
//! Every failure is an `Err`, never a silently skipped file (ADR 0001).

use crate::rules::package;
use crate::rules::{PROTECTED_DIRS, PROTECTED_NAMES, protected, watched};
use crate::{ChangedFile, Finding, answers, is_go_file, is_test_file, parse, python};
use gix::index::entry::Mode;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

/// `.git/config` never shows in a diff, so an agent can point `core.fsmonitor` at a script that
/// tells git nothing changed. `git replace` swaps an object for another one locally, so the base
/// could be made to read as something else. Every git call turns both off.
const GIT_FLAGS: [&str; 3] = ["-c", "core.fsmonitor=false", "--no-replace-objects"];

/// Runs git in `dir` and returns what it printed, or an error that says what failed.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .current_dir(dir)
        .args(GIT_FLAGS)
        .args(args)
        .output()
        .map_err(|e| format!("could not run git: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "`git {}` failed: {}",
            args.join(" "),
            stderr.trim()
        ));
    }
    String::from_utf8(out.stdout)
        .map_err(|_| format!("`git {}` printed text that isn't UTF-8", args.join(" ")))
}

fn read(root: &Path, path: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(path))
        .map(lf)
        .map_err(|e| format!("could not read {path}: {e}"))
}

/// Text with Windows line ends made Unix ones. With `core.autocrlf` git stores LF and the
/// checkout has CRLF, so the two sides of a file must be compared, and approval keys hashed,
/// the same way on every OS: same diff in, same verdict out.
fn lf(text: String) -> String {
    match text.contains('\r') {
        true => text.replace("\r\n", "\n"),
        false => text,
    }
}

/// The base side of every file, read in-process with gitoxide (ADR 0033). Each path is
/// remembered, as helpers are often read more than once.
struct Blobs<'r> {
    repo: &'r gix::Repository,
    base: gix::Tree<'r>,
    seen: HashMap<String, Option<Vec<u8>>>,
}

impl Blobs<'_> {
    /// The file's bytes at the merge base, or None if it isn't there.
    fn get(&mut self, path: &str) -> Result<Option<Vec<u8>>, String> {
        if let Some(bytes) = self.seen.get(path) {
            return Ok(bytes.clone());
        }
        let failed = |e: &dyn std::fmt::Display| format!("could not read {path} from git: {e}");
        let bytes = match self
            .base
            .lookup_entry_by_path(path)
            .map_err(|e| failed(&e))?
        {
            Some(entry) if entry.mode().is_tree() => {
                return Err(format!("{path} is a folder in the merge base"));
            }
            Some(entry) if !entry.mode().is_commit() => Some(
                self.repo
                    .find_blob(entry.object_id())
                    .map_err(|e| failed(&e))?
                    .detach()
                    .data,
            ),
            _ => None,
        };
        self.seen.insert(path.to_string(), bytes.clone());
        Ok(bytes)
    }

    /// The base text, which must be there and be UTF-8, with CRLF made LF.
    fn text(&mut self, path: &str) -> Result<String, String> {
        let bytes = self
            .get(path)?
            .ok_or(format!("{path} isn't in the merge base"))?;
        String::from_utf8(bytes)
            .map(lf)
            .map_err(|_| format!("{path} in the merge base isn't UTF-8"))
    }
}

/// `git merge-base HEAD <base>`, resolved as `merge_base` in git's own terms: a branch or remote
/// branch of that name wins over a tag, and once one exists it is the only candidate, so
/// sharing no history with HEAD is an error, never a fall back to a tag. Anything else (a
/// commit, `HEAD~3`) is read as written.
///
/// If a remote has the base branch, that copy is the base instead, so a commit the agent puts
/// on local `main` is still in the diff until it's pushed (ADR 0039). With several remotes (a
/// fork and its upstream) the newest shared commit wins. Also returns whether a remote's copy
/// was used.
fn merge_base<'r>(
    repo: &'r gix::Repository,
    base: &str,
) -> Result<(gix::Commit<'r>, bool), String> {
    let failed = |e: &dyn std::fmt::Display| format!("no merge base of HEAD and `{base}`: {e}");
    let commit = |spec: &str| {
        let id = repo.rev_parse_single(spec).map_err(|e| failed(&e))?;
        let commit = id
            .object()
            .map_err(|e| failed(&e))?
            .peel_to_commit()
            .map_err(|e| failed(&e))?;
        Ok::<_, String>(commit.id)
    };
    let exists = |full: &str| repo.try_find_reference(full).is_ok_and(|r| r.is_some());
    let head = commit("HEAD")?;
    let pushed = repo
        .remote_names()
        .iter()
        .map(|remote| format!("refs/remotes/{remote}/{base}"))
        // `HEAD` is the commit as written, not a clone's `refs/remotes/origin/HEAD`.
        .filter(|full| base != "HEAD" && exists(full))
        .map(|full| commit(&full))
        .collect::<Result<Vec<_>, _>>()?;
    if !pushed.is_empty() {
        let shared = repo
            .merge_bases_many(head, &pushed)
            .map_err(|e| failed(&e))?;
        // None shared (an unrelated remote): the local branch decides.
        if let Some(id) = shared.first() {
            let commit = repo.find_commit(id.detach()).map_err(|e| failed(&e))?;
            return Ok((commit, true));
        }
    }
    let spec = ["refs/heads/", "refs/remotes/"]
        .iter()
        .map(|prefix| format!("{prefix}{base}"))
        .find(|full| exists(full))
        .unwrap_or_else(|| base.to_string());
    let id = repo
        .merge_base(head, commit(&spec)?)
        .map_err(|e| failed(&e))?;
    let id = id.ok_or_else(|| failed(&"they share no history"))?;
    let commit = repo.find_commit(id.detach()).map_err(|e| failed(&e))?;
    Ok((commit, false))
}

/// The settings that change what git shows, as `git config --get-regexp` prints them: clean
/// filters and sparse checkout.
fn filter_and_sparse_config(repo: &gix::Repository) -> String {
    let mut out = String::new();
    let config = repo.config_snapshot();
    let file = config.plumbing();
    for section in file.sections() {
        let header = section.header();
        let name = header.name().to_string().to_lowercase();
        let keys: &[&str] = match name.as_str() {
            "filter" => &["clean", "process"],
            "core" => &["sparsecheckout"],
            _ => continue,
        };
        for key in keys {
            for value in section.values(key) {
                match header.subsection_name() {
                    Some(sub) => out += &format!("{name}.{sub}.{key} {value}\n"),
                    None => out += &format!("{name}.{key} {value}\n"),
                }
            }
        }
    }
    out
}

/// The files a clean filter applies to. Git diffs the filter's output, not the file, so a
/// filter could hide any edit (`filter.x.clean = cat base.go` with `*_test.go filter=x`):
/// Go and Python files are compared byte for byte instead, and a protected or watched one warns. A
/// `process` filter runs in place of `clean`, so both count. Git LFS is left out only while every LFS command is its standard
/// one. No git call when no filter is set, which is nearly always.
fn filtered_files(root: &Path, config: &str) -> Result<Vec<String>, String> {
    let mut filters: Vec<&str> = Vec::new();
    let mut custom_lfs = false;
    for line in config.lines() {
        let (key, command) = line.split_once(' ').unwrap_or((line, ""));
        let Some(name) = key.strip_prefix("filter.").and_then(|k| {
            k.strip_suffix(".clean")
                .or_else(|| k.strip_suffix(".process"))
        }) else {
            continue;
        };
        if name == "lfs" {
            let standard = [
                "git-lfs clean -- %f",
                "git-lfs filter-process",
                "git-lfs filter-process --skip",
            ];
            custom_lfs |= !standard.contains(&command.trim());
        } else {
            filters.push(name);
        }
    }
    if custom_lfs {
        filters.push("lfs");
    }
    if filters.is_empty() {
        return Ok(Vec::new());
    }
    let go_files = git(
        root,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    )?;
    let mut child = Command::new("git")
        .current_dir(root)
        .args(["check-attr", "-z", "--stdin", "filter"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("could not run git: {e}"))?;
    std::io::Write::write_all(
        &mut child.stdin.take().ok_or("no stdin for git")?,
        go_files.as_bytes(),
    )
    .map_err(|e| format!("could not run git: {e}"))?;
    let out = child
        .wait_with_output()
        .map_err(|e| format!("could not run git: {e}"))?;
    if !out.status.success() {
        return Err("git check-attr failed while looking for clean filters".to_string());
    }
    // -z output: path, attribute, value, each NUL-terminated.
    let out = String::from_utf8_lossy(&out.stdout);
    let fields: Vec<&str> = out.split('\0').collect();
    Ok(fields
        .chunks(3)
        .filter(|f| f.len() == 3 && filters.contains(&f[2]))
        .map(|f| f[0].to_string())
        .collect())
}

/// What a git call run on a scoped thread returned.
fn joined<T>(call: std::thread::ScopedJoinHandle<'_, Result<T, String>>) -> Result<T, String> {
    call.join()
        .unwrap_or_else(|_| Err("a thread running git panicked".to_string()))
}

/// `git diff --name-status` from the merge base to the working tree. Git skips a file whose size
/// and modification time match its index entry, so an edit of the same size with the old time put
/// back (or `core.checkStat=minimal` in `.git/config`) would never show. So every tracked file
/// testguard can read is also hashed here, on every core, and git compares the content of the
/// ones that aren't what the index says and that it didn't list.
fn diff(
    root: &Path,
    index: &Path,
    entries: &gix::index::File,
    merge_base: &str,
) -> Result<String, String> {
    let (status, edited) = std::thread::scope(|s| {
        let status = s.spawn(|| git_diff(root, index, merge_base, false, &[]));
        let edited = not_as_indexed(root, entries);
        (joined(status), edited)
    });
    let status = status?;
    let listed: HashSet<&str> = status.split('\0').collect();
    let mut hidden = edited;
    hidden.retain(|path| !listed.contains(path.as_str()));
    if hidden.is_empty() {
        return Ok(status);
    }
    // Too many to name on a command line: all of them.
    if hidden.len() > 200 {
        hidden.clear();
    }
    Ok(status + &git_diff(root, index, merge_base, true, &hidden)?)
}

/// The tracked files testguard can read whose content on disk isn't what the index says. One that
/// is gone from disk is left out, as git always sees that.
fn not_as_indexed(root: &Path, index: &gix::index::File) -> Vec<String> {
    let entries: Vec<_> = index
        .entries()
        .iter()
        .filter(|e| ![Mode::DIR, Mode::COMMIT].contains(&e.mode))
        .map(|e| (e.path(index).to_string(), e))
        .filter(|(path, _)| can_matter(path))
        .collect();
    let edited = crate::on_every_core(&entries, |(path, entry)| {
        let file = root.join(path);
        let link = std::fs::symlink_metadata(&file).is_ok_and(|m| m.is_symlink());
        let bytes = match link {
            true => std::fs::read_link(&file).map(|to| to.into_os_string().into_encoded_bytes()),
            false => std::fs::read(&file),
        };
        let bytes = match bytes {
            Ok(bytes) => bytes,
            Err(e) => return e.kind() != std::io::ErrorKind::NotFound,
        };
        let same = |bytes: &[u8]| {
            gix::objs::compute_hash(entry.id.kind(), gix::objs::Kind::Blob, bytes)
                .is_ok_and(|id| id == entry.id)
        };
        // With `core.autocrlf` the checkout has CRLF and the index LF. In a protected file that can
        // be an edit too (see `changed_files`), so git, which knows the settings, decides there.
        let as_indexed = match bytes.contains(&b'\r') {
            false => same(&bytes),
            true if protected(path).is_some() => false,
            true => same(&bytes) || String::from_utf8(bytes).is_ok_and(|t| same(lf(t).as_bytes())),
        };
        !as_indexed
    });
    let edited = entries
        .into_iter()
        .zip(edited)
        .filter(|(_, edited)| *edited);
    edited.map(|((path, _), _)| path).collect()
}

/// Whether testguard ever reads a file of this name: source files, and what decides how tests run.
fn can_matter(path: &str) -> bool {
    path.ends_with(".py")
        || is_go_file(path)
        || crate::is_go_mod(path)
        || crate::rules::python_config(path)
        || protected(path).is_some()
        || watched(path).is_some()
}

/// `git diff --name-status` from the merge base to the working tree, of `paths` or of every file if
/// there are none. It runs on a copy of the index, as git would write what it learned to the real
/// one. With `by_content` the copy is dated 1970, which makes every entry "racily clean" to git: it
/// then reads the file instead of trusting its stat.
fn git_diff(
    root: &Path,
    index: &Path,
    merge_base: &str,
    by_content: bool,
    paths: &[String],
) -> Result<String, String> {
    // Beside the real index, not in a shared temp folder. create_new never follows a symlink
    // planted at the name; a leftover from a killed run is removed first.
    let mut name = index.as_os_str().to_owned();
    name.push(format!(".testguard-{}", std::process::id()));
    let copy = std::path::PathBuf::from(name);
    // No index yet (nothing ever staged) is an empty one.
    if index.exists() {
        let _ = std::fs::remove_file(&copy);
        let copied = std::fs::File::options()
            .write(true)
            .create_new(true)
            .open(&copy)
            .and_then(|mut to| {
                let mut from = std::fs::File::open(index)?;
                std::io::copy(&mut from, &mut to)?;
                to.set_modified(match by_content {
                    true => std::time::UNIX_EPOCH + std::time::Duration::from_secs(1),
                    false => from.metadata()?.modified()?,
                })
            });
        if let Err(e) = copied {
            let _ = std::fs::remove_file(&copy);
            return Err(format!("could not copy the git index: {e}"));
        }
    }
    let out = Command::new("git")
        .current_dir(root)
        .env("GIT_INDEX_FILE", &copy)
        .args(GIT_FLAGS)
        .arg("--literal-pathspecs")
        .args(["diff", "--name-status", "--no-renames", "-z", merge_base])
        .arg("--")
        .args(paths)
        .output();
    let _ = std::fs::remove_file(&copy);
    let out = out.map_err(|e| format!("could not run git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "`git diff --name-status` failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout)
        .map_err(|_| "`git diff` printed text that isn't UTF-8".to_string())
}

/// Warnings that only `testguard check` shows (ADR 0023), since they hold for every edit in a
/// session: the base branch checked out with no remote copy (`pushed` false), so its commits
/// are part of the base, and protected files git ignores, which never show in a diff (a
/// `.claude/settings.local.json` turning off hooks, a `GNUmakefile` that make prefers over
/// `Makefile`). `head` is HEAD's full ref name (`HEAD` when detached), `ignored` the output of
/// `ignored_protected_files`.
fn git_state_warnings(base: &str, head: &str, pushed: bool, ignored: &str) -> Vec<Finding> {
    let mut warnings = Vec::new();
    let warn = |path: &str, message: String| Finding {
        warn: true,
        path: path.to_string(),
        message,
    };
    // On a base branch no remote has, commits are part of the base, so the diff never shows them.
    if !pushed && head == format!("refs/heads/{base}") {
        warnings.push(warn(
            ".git/HEAD",
            format!(
                "the base branch `{base}` is checked out, so changes committed on it are part of \
                 the base and never checked. Work on a branch; CI on the pull request checks \
                 the rest."
            ),
        ));
    }
    for path in ignored.split('\0').filter(|p| protected(p).is_some()) {
        warnings.push(warn(
            path,
            format!(
                "is {} that git ignores, so its edits never show in a diff. Check that it \
                 doesn't skip tests or turn off hooks.",
                protected(path).unwrap_or("a protected file")
            ),
        ));
    }
    warnings
}

/// The ignored files that may be protected, NUL-separated.
fn ignored_protected_files(root: &Path) -> Result<String, String> {
    let mut list = vec![
        "ls-files",
        "-z",
        "--others",
        "--ignored",
        "--exclude-standard",
        "--",
    ];
    let globs: Vec<String> = PROTECTED_NAMES
        .iter()
        .map(|(name, _)| format!(":(glob)**/{name}"))
        .chain(
            PROTECTED_DIRS
                .iter()
                .map(|(dir, _)| format!(":(glob)**/{dir}**")),
        )
        .chain([":(glob)**/.claude/settings*.json".to_string()])
        .collect();
    list.extend(globs.iter().map(String::as_str));
    git(root, &list)
}

/// The test files that differ between the merge base with `base` and the working tree,
/// committed or not, including new untracked files, plus the context `check` needs to follow
/// helpers (see `ChangedFile`).
///
/// Also returns warnings about git state that hides changes from the diff (ADR 0023): a
/// sparse checkout missing a file it should have, and a filter on a protected or watched file.
/// With `git_state`, also the warnings only `testguard check` shows (`git_state_warnings`),
/// last.
pub fn changed_files(
    base: &str,
    git_state: bool,
) -> Result<(Vec<ChangedFile>, Vec<Finding>), String> {
    // Replace objects off, as `--no-replace-objects` does for every git call (GIT_FLAGS): a
    // `git replace` must not change what the base reads as.
    let repo = gix::discover_with_environment_overrides_opts(
        ".",
        Default::default(),
        gix::open::Options::default().cli_overrides(["core.useReplaceRefs=false"]),
    )
    .map_err(|e| format!("could not open the git repository: {e}"))?;
    // gix gives paths relative to the current folder; the git calls below run in the top level.
    let absolute = |path: &Path| {
        std::path::absolute(path).map_err(|e| format!("could not resolve {}: {e}", path.display()))
    };
    let root = absolute(
        repo.workdir()
            .ok_or("this git repository has no working tree")?,
    )?;
    let root = root.as_path();
    let index = absolute(&repo.index_path())?;
    let index = index.as_path();
    let entries = repo
        .index_or_empty()
        .map_err(|e| format!("could not read the git index: {e}"))?;
    let head = repo
        .head_name()
        .map_err(|e| format!("could not read HEAD: {e}"))?
        .map_or("HEAD".to_string(), |name| name.as_bstr().to_string());
    let head = head.as_str();
    let (commit, pushed) = merge_base(&repo, base)?;
    let merge_base = commit.id.to_string();
    let merge_base = merge_base.as_str();
    let blobs = RefCell::new(Blobs {
        repo: &repo,
        base: commit
            .tree()
            .map_err(|e| format!("could not read the merge base: {e}"))?,
        seen: HashMap::new(),
    });
    let mut warnings = Vec::new();
    let warn = |path: &str, message: String| Finding {
        warn: true,
        path: path.to_string(),
        message,
    };

    // Every changed path with git's status letter; untracked files count as added.
    // -z: NUL-separated pairs of status letter and path. --no-renames: a rename is a
    // delete plus an add, and the deleted-test rule decides what counts as a rename.
    // A git process costs about 25 ms on Windows, so calls that don't need each other's
    // output run at the same time (ADR 0030). Errors still come in the order of the calls.
    let config = filter_and_sparse_config(&repo);
    // The queries of the language most files are in compile while git runs (ADR 0019).
    let count = |ending: &[u8]| {
        let all = entries.entries().iter();
        all.filter(|e| e.path(&entries).ends_with(ending)).count()
    };
    let python_first = count(b".py") > count(b".go");
    std::thread::spawn(if python_first {
        python::prepare
    } else {
        crate::prepare
    });
    let (status, listed, ignored) = std::thread::scope(|s| {
        let ignored = git_state.then(|| s.spawn(|| ignored_protected_files(root)));
        // Tracked files with their flags and untracked ones (tagged `?`), in one call.
        let listed = s.spawn(|| {
            git(
                root,
                &[
                    "ls-files",
                    "-v",
                    "-z",
                    "--cached",
                    "--others",
                    "--exclude-standard",
                ],
            )
        });
        let status = diff(root, index, &entries, merge_base);
        (status, joined(listed), ignored.map(joined))
    });
    let status = status?;
    let mut changed = BTreeMap::new();
    let mut fields = status.split('\0').filter(|s| !s.is_empty());
    while let (Some(kind), Some(path)) = (fields.next(), fields.next()) {
        changed.insert(path.to_string(), kind.to_string());
    }
    // The other language's only now, as they would slow a check that needs none of them.
    if !python_first && changed.keys().any(|p| p.ends_with(".py")) {
        std::thread::spawn(python::prepare);
    }
    if python_first && changed.keys().any(|p| is_go_file(p)) {
        std::thread::spawn(crate::prepare);
    }
    // The last value wins, as in git. Only a plain true counts (a bare key is true): any other
    // value reads as no sparse checkout, so a missing file counts as deleted.
    let sparse = config
        .lines()
        .filter_map(|line| line.strip_prefix("core.sparsecheckout"))
        .next_back()
        .is_some_and(|v| {
            matches!(
                v.trim().to_lowercase().as_str(),
                "" | "true" | "yes" | "on" | "1"
            )
        });
    // A Go or Python file behind a clean filter: compare the bytes on disk with the base, since
    // git compares the filter's output.
    for path in filtered_files(root, &config)? {
        if !is_go_file(&path) && !path.ends_with(".py") {
            if let Some(what) = protected(&path).or(watched(&path)) {
                warnings.push(warn(
                    &path,
                    format!(
                        "is {what} behind a git filter, so git compares the filter's output \
                         and testguard can't tell whether it was edited."
                    ),
                ));
            }
            continue;
        }
        if changed.contains_key(&path) {
            continue;
        }
        let base = blobs.borrow_mut().get(&path)?;
        let disk = std::fs::read(root.join(&path)).ok();
        let kind = match (base, disk) {
            (Some(base), Some(bytes)) if bytes == base => continue,
            // Encrypted in git (git-crypt), such as a `secrets.py`: there is nothing to compare.
            (Some(base), Some(_))
                if path.ends_with(".py") && std::str::from_utf8(&base).is_err() =>
            {
                warnings.push(warn(
                    &path,
                    "is behind a git filter and isn't text in the merge base, so testguard can't \
                     tell whether it was edited."
                        .to_string(),
                ));
                continue;
            }
            (Some(_), Some(_)) => "M",
            (Some(_), None) => "D",
            (None, Some(_)) => "A",
            (None, None) => continue,
        };
        changed.insert(path, kind.to_string());
    }
    let index = listed?;
    for entry in index.split('\0') {
        if let Some(path) = entry.strip_prefix("? ") {
            changed.insert(path.to_string(), "A".to_string());
        }
    }
    // `git update-index --assume-unchanged` or `--skip-worktree` makes `git diff` trust the
    // index for a file and miss its edits. ls-files -v tags skip-worktree `S` (`s` with both
    // flags) and assume-unchanged with another lowercase letter. A flagged file on disk is
    // read as changed; one gone from disk is deleted, unless it's skip-worktree in a sparse
    // checkout, which leaves such files off disk on purpose.
    // shortcut: in a sparse checkout, a skip-worktree file deleted from disk only warns, see brain/maps/blind-spots.md
    for entry in index
        .split('\0')
        .filter(|e| !e.is_empty() && !e.starts_with("? "))
    {
        let Some((tag, path)) = entry.split_once(' ') else {
            return Err(format!(
                "`git ls-files -v` printed an entry without a tag: {entry}"
            ));
        };
        let skip_worktree = tag == "S" || tag == "s";
        let assume_unchanged = tag.chars().all(|c| c.is_ascii_lowercase());
        if !(skip_worktree || assume_unchanged) || changed.contains_key(path) {
            continue;
        }
        let on_disk = root.join(path).is_file();
        if !on_disk && skip_worktree && sparse {
            // A sparse checkout leaves out whole folders; a file missing from a folder that is
            // there was likely deleted.
            if root.join(package(path)).is_dir() {
                warnings.push(warn(
                    path,
                    "is missing from a folder the sparse checkout includes, and git was told \
                     to skip it, so a deletion wouldn't show. Check that it wasn't deleted."
                        .to_string(),
                ));
            }
            continue;
        }
        let in_base = blobs.borrow_mut().get(path)?.is_some();
        let kind = match (in_base, on_disk) {
            (true, true) => "M",
            (false, true) => "A",
            (true, false) => "D",
            (false, false) => continue,
        };
        changed.insert(path.to_string(), kind.to_string());
    }

    // Both versions of a file: from the merge base and the working tree if it changed,
    // otherwise the same text on both sides.
    let load = |path: &str| -> Result<ChangedFile, String> {
        let show = || blobs.borrow_mut().text(path);
        let (before, after) = match changed.get(path).map(String::as_str) {
            None => {
                let text = read(root, path)?;
                (Some(text.clone()), Some(text))
            }
            Some("A") => (None, Some(read(root, path)?)),
            Some("D") => (Some(show()?), None),
            Some(_) => (Some(show()?), Some(read(root, path)?)),
        };
        Ok(ChangedFile {
            path: path.to_string(),
            before,
            after,
        })
    };

    // A file, if there is one at this path on either side.
    let load_if_present =
        |path: &str| (root.join(path).is_file() || changed.contains_key(path)).then(|| load(path));

    // Changed protected files (CI, runner and hook config). A test file among them is loaded
    // with the test files below, so it isn't read twice.
    let mut files = Vec::new();
    // testguard's own config, changed or not: its base version says which paths to ignore.
    // A changed one is protected and loaded below.
    if !changed.contains_key(crate::config::PATH)
        && let Some(file) = load_if_present(crate::config::PATH)
    {
        files.push(file?);
    }
    for path in changed.keys().filter(|p| crate::rules::python_config(p)) {
        files.push(load(path)?);
    }
    for path in changed
        .keys()
        .filter(|p| protected(p).is_some() && !is_test_file(p))
    {
        let mut file = load(path)?;
        // Same text but listed as changed: git saw a mode change, such as a hook script made
        // non-executable. Note it in the text so the protected-file rule sees a change.
        if file.before.is_some() && file.before == file.after {
            let raw = git(
                root,
                &[
                    "diff",
                    "--raw",
                    "--no-renames",
                    "-z",
                    merge_base,
                    "--",
                    path,
                ],
            )?;
            let modes: Vec<&str> = raw.split_whitespace().take(2).collect();
            if let [old, new] = modes[..]
                && old.trim_start_matches(':') != new
            {
                let note = format!("\n[file mode {} -> {new}]", old.trim_start_matches(':'));
                file.after = file.after.map(|text| text + &note);
            } else if file.after.is_some() {
                // Or only line ends changed, which `lf` hides: a hook script with CRLF breaks
                // under bash. Git hashes the file as it would store it, so autocrlf's own CRLF
                // (an assume-unchanged file in a Windows checkout) isn't a change.
                let disk = git(root, &["hash-object", "--", path])?;
                let base = git(root, &["rev-parse", &format!("{merge_base}:{path}")])?;
                if disk.trim() != base.trim() {
                    file.after = file.after.map(|text| text + "\n[line endings changed]");
                }
            }
        }
        files.push(file);
    }
    // What a changed one is judged with: the other pytest and coverage configs in its folder,
    // one of which may be read instead, and the package a `pytest.py` is a part of (ADR 0060).
    let mut beside = BTreeSet::new();
    for path in changed.keys() {
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        let mut configs = python::CONFIGS
            .iter()
            .chain(&crate::config_edits::COVERAGE_CONFIGS);
        if configs.clone().any(|c| *c == name) {
            let paths = configs.by_ref().map(|c| format!("{folder}/{c}"));
            beside.extend(paths.map(|p| p.trim_start_matches('/').to_string()));
        }
        beside.extend(crate::rules::package_of_pytest(path));
        // Or that a new config takes over from.
        let other = match name {
            "tox.ini" | "setup.cfg" => "tox.toml",
            "pixi.toml" | "hatch.toml" => "pyproject.toml",
            _ => continue,
        };
        beside.insert(
            format!("{folder}/{other}")
                .trim_start_matches('/')
                .to_string(),
        );
    }
    for path in beside {
        if !files.iter().any(|f| f.path == path)
            // A changed tox.toml is read below, with the watched files.
            && !(changed.contains_key(&path) && watched(&path).is_some())
            && let Some(file) = load_if_present(&path)
        {
            files.push(file?);
        }
    }
    // Watched files only warn (ADR 0023), so reading one must never block: any encoding reads.
    for (path, kind) in changed
        .iter()
        .filter(|(p, _)| watched(p).is_some() && protected(p).is_none())
    {
        let lossy = |bytes: Vec<u8>| lf(String::from_utf8_lossy(&bytes).into_owned());
        let show = || {
            blobs
                .borrow_mut()
                .get(path)
                .map(|bytes| lossy(bytes.unwrap_or_default()))
        };
        let disk = || {
            std::fs::read(root.join(path))
                .map(lossy)
                .map_err(|e| format!("could not read {path}: {e}"))
        };
        files.push(ChangedFile {
            path: path.clone(),
            before: if kind == "A" { None } else { Some(show()?) },
            after: if kind == "D" { None } else { Some(disk()?) },
        });
    }
    let mut modules = Vec::new();
    let mut todo = Vec::new();
    for path in changed.keys().filter(|p| is_test_file(p)) {
        files.push(load(path)?);
        todo.push(package(path).to_string());
    }
    // The pytest configs above each changed Python file, changed or not: their base
    // versions say which files hold tests.
    let configs: BTreeSet<String> = changed
        .keys()
        .filter(|p| p.ends_with(".py"))
        .flat_map(|p| crate::python_config_paths(p))
        .collect();
    for config in configs {
        if !files.iter().any(|f| f.path == config)
            && let Some(file) = load_if_present(&config)
        {
            files.push(file?);
        }
    }
    for path in changed.keys().filter(|p| p.ends_with(".py")) {
        // Test files, and any other module, which may be a pytest plugin with hooks.
        if !files.iter().any(|f| &f.path == path) {
            files.push(load(path)?);
        }
    }
    // Python test files whose imports may hold skips: the changed ones, and those that import a
    // changed module that mentions a skip (a helper, a skip mark), found by name first, since
    // their tests can gain its skips unchanged.
    let is_python_test = |path: &str, files: &[ChangedFile]| {
        crate::python_names(path, files).map_or(true, |n| n.is_test_file(path))
    };
    let mut python_tests = BTreeSet::new();
    let mut importers_by_name = BTreeSet::new();
    let mut warned_tests = BTreeSet::new();
    let mut no_config = HashSet::new();
    let tracked: Vec<&str> = index
        .split('\0')
        .filter_map(|entry| entry.split_once(' '))
        .filter(|(tag, path)| *tag != "?" && path.ends_with(".py"))
        .map(|(_, path)| path)
        .collect();
    let mut skip_words = BTreeSet::new();
    for path in changed.keys().filter(|p| p.ends_with(".py")) {
        let is_test = is_python_test(path, &files);
        if is_test {
            python_tests.insert(path.clone());
        }
        let Some(file) = files.iter().find(|f| &f.path == path) else {
            continue;
        };
        let skips = !is_test
            && [&file.before, &file.after]
                .iter()
                .filter_map(|t| t.as_deref())
                .any(|t| t.to_lowercase().contains("skip") || t.contains("xfail"));
        let word = module_word(path);
        if skips && !word.is_empty() {
            // A package's `__init__.py` that skips as it loads stops every test in it, whatever
            // they import.
            let after = file.after.as_deref().map(python::module);
            let stops = after.is_some_and(|m| m.skips().any(|(n, _)| n == python::WHOLE_MODULE));
            let package = path.strip_suffix("__init__.py").filter(|_| stops);
            if let Some(folder) = package {
                for test in tracked.iter().filter(|p| p.starts_with(folder)) {
                    load_configs(test, &mut files, &mut no_config, &load_if_present)?;
                    if is_python_test(test, &files) {
                        python_tests.insert(test.to_string());
                    }
                }
            }
            skip_words.insert(word.to_string());
        }
    }
    for importer in naming(root, &tracked, &skip_words) {
        load_configs(&importer, &mut files, &mut no_config, &load_if_present)?;
        if is_python_test(&importer, &files) {
            importers_by_name.insert(importer);
        }
    }
    // Both versions of the changed test code, for the two searches below.
    let code = files
        .iter()
        .filter(|f| f.before != f.after && f.path.ends_with(".py") && python::test_code(&f.path))
        .flat_map(|f| [&f.before, &f.after]);
    let code: Vec<_> = code.flatten().map(|text| python::module(text)).collect();
    python::read_code(code.iter());
    // The test files that may take the cases of a `parametrize` or a loop from something that shrank.
    for file in files.iter().filter(|f| changed.contains_key(&f.path)) {
        let smaller = smaller_sources(file);
        let name = file.path.trim_end_matches(".py");
        let name = name.trim_end_matches("/__init__");
        let word = name.rsplit('/').next().unwrap_or(name);
        if smaller.is_empty() || word.is_empty() {
            continue;
        }
        let users = naming(root, &tracked, &smaller).into_iter();
        warned_tests.extend(users.filter(|path| {
            let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
            // What is in a conftest.py needs no import.
            let folder = file.path.strip_suffix("conftest.py");
            (text.contains("parametrize") || text.contains("for "))
                && (folder.is_some_and(|f| path.starts_with(f))
                    || !python::mentions(&text, word).is_empty())
        }));
    }
    // Those that may call a helper that gives another value now.
    for file in files.iter().filter(|f| changed.contains_key(&f.path)) {
        let answers = other_answers(file);
        let word = module_word(&file.path);
        let users = naming(root, &tracked, &answers).into_iter();
        warned_tests.extend(users.filter(|path| {
            let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
            // What is in a conftest.py needs no import, and most tests only name a fixture, whose
            // value isn't followed.
            if let Some(folder) = file.path.strip_suffix("conftest.py") {
                let called = |name: &String| {
                    let mut places = python::mentions(&text, name).into_iter();
                    places.any(|at| text[at + name.len()..].trim_start().starts_with('('))
                };
                return path.starts_with(folder) && answers.iter().any(called);
            }
            !word.is_empty() && !python::mentions(&text, word).is_empty()
        }));
    }
    // A changed module that gives its importers what it gave before can't change a test
    // (`skipna` is no skip), and a package's core modules have hundreds of test files.
    let mut matters: BTreeSet<&String> = changed.keys().collect();
    if !importers_by_name.is_empty() {
        let modules: Vec<&ChangedFile> = files
            .iter()
            .filter(|f| f.before != f.after && f.path.ends_with(".py"))
            .collect();
        let same = crate::on_every_core(&modules, |f| match (&f.before, &f.after) {
            (Some(old), Some(new)) => python::module(old).same_for_importers(&python::module(new)),
            _ => false,
        });
        // The functions of test code are followed too, so there a test must also name none that differ.
        let mut code = Vec::new();
        let mut others = false;
        for (file, same) in modules.into_iter().zip(same) {
            let is_code = python::test_code(&file.path) || is_python_test(&file.path, &files);
            match (same, is_code) {
                (true, true) => code.push(file),
                (true, false) => _ = matters.remove(&file.path),
                (false, _) => others = true,
            }
        }
        // Only those that lead to a change: often none do, and then there is nothing to search for.
        importers_by_name = reaching(root, importers_by_name, &changed, &matters);
        // Reading more files than this costs more than the importers it can leave out.
        let most = importers_by_name.len() / 4;
        if !others && let Some(names) = different_names(root, &tracked, &code, most) {
            let importers: Vec<&str> = importers_by_name.iter().map(String::as_str).collect();
            importers_by_name = naming(root, &importers, &names).into_iter().collect();
        }
    }
    python_tests.extend(importers_by_name);
    // The tests that can reach a skip that a changed module gives now, through any number of
    // modules that only pass its name on (`from app.a import need`). Each round is one further.
    let mut follow_skips: BTreeSet<String> = changed
        .keys()
        .filter(|p| python_tests.contains(*p))
        .cloned()
        .collect();
    let both = files.iter().filter(|f| changed.contains_key(&f.path));
    let both = both.filter(|f| f.path.ends_with(".py"));
    let mut sides = Sides {
        root,
        changed: both
            .map(|f| {
                let side = |text: &Option<String>| text.as_deref().map(python::module);
                (f.path.clone(), [side(&f.before), side(&f.after)])
            })
            .collect(),
        unchanged: BTreeMap::new(),
    };
    let both = sides.changed.values();
    python::parse_all(both.flatten().flatten());
    let given: [crate::GivenSkips; 2] = Default::default();
    let mut gained: BTreeMap<String, BTreeSet<String>> = changed
        .keys()
        .filter(|p| p.ends_with(".py"))
        .map(|p| {
            let is_test = python_tests.contains(p);
            (p.clone(), gained_skips(p, is_test, &mut sides, &given))
        })
        .collect();
    let mut known = BTreeSet::new();
    loop {
        gained.retain(|path, names| {
            names.retain(|name| known.insert((path.clone(), name.clone())));
            !names.is_empty()
        });
        if gained.is_empty() {
            break;
        }
        let mut names: BTreeSet<String> = gained.values().flatten().cloned().collect();
        names.insert("import *".to_string());
        let words = gained.keys().map(|p| module_word(p).to_string()).collect();
        let named = naming(root, &tracked, &names);
        let named: Vec<&str> = named.iter().map(String::as_str).collect();
        let by_module: HashSet<String> = naming(root, &named, &words).into_iter().collect();
        let mut next = BTreeMap::new();
        for path in named {
            if !by_module.contains(path) && !package_of(path, &gained) {
                continue;
            }
            let bytes = std::fs::read(root.join(path)).unwrap_or_default();
            let names = imported_from(path, &String::from_utf8_lossy(&bytes), &gained);
            if names.is_empty() {
                continue;
            }
            load_configs(path, &mut files, &mut no_config, &load_if_present)?;
            if is_python_test(path, &files) {
                follow_skips.insert(path.to_string());
            }
            next.insert(path.to_string(), names);
        }
        gained = next;
    }
    python_tests.extend(follow_skips.iter().cloned());
    // The test files that inherit one of these classes, by file, through any number of modules.
    let inheritors = |mut loose: BTreeMap<String, BTreeSet<String>>,
                      files: &mut Vec<ChangedFile>,
                      no_config: &mut HashSet<String>|
     -> Result<BTreeSet<String>, String> {
        let mut tests = BTreeSet::new();
        let mut known = BTreeSet::new();
        loop {
            loose.retain(|path, names| {
                names.retain(|name| known.insert((path.clone(), name.clone())));
                !names.is_empty()
            });
            if loose.is_empty() {
                return Ok(tests);
            }
            let mut names: BTreeSet<String> = loose.values().flatten().cloned().collect();
            names.insert("import *".to_string());
            let mut next = BTreeMap::new();
            for path in naming(root, &tracked, &names) {
                let bytes = std::fs::read(root.join(&path)).unwrap_or_default();
                let module = python::module(&lf(String::from_utf8_lossy(&bytes).into_owned()));
                let found = inheriting(&path, &module, &loose);
                if found.is_empty() {
                    continue;
                }
                load_configs(&path, files, no_config, &load_if_present)?;
                if is_python_test(&path, files) {
                    tests.insert(path.clone());
                }
                next.insert(path, found);
            }
            loose = next;
        }
    };
    // The tests that inherit a class with tests from a changed file: without them nothing says
    // that `class PayMixin:` holds tests.
    let mut loose: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for file in files.iter().filter(|f| changed.contains_key(&f.path)) {
        let Some(before) = file.before.as_ref().filter(|_| file.path.ends_with(".py")) else {
            continue;
        };
        let Ok(names) = crate::python_names(&file.path, &files) else {
            continue;
        };
        let names = match names.is_test_file(&file.path) {
            true => names,
            false if python::shared_test_code(&file.path) => names.only_shared(),
            false => continue,
        };
        let sides = [Some(before), file.after.as_ref()].into_iter().flatten();
        let modules: Vec<_> = sides.map(|text| python::module(text)).collect();
        let found = modules
            .iter()
            .flat_map(|m| m.loose_classes(&names))
            .cloned();
        loose.insert(file.path.clone(), found.collect());
    }
    python_tests.extend(inheritors(loose, &mut files, &mut no_config)?);
    // The tests that can reach a helper that checks less than before, unchanged or not. Each
    // round is one module further away: the files that name a weaker helper and its module, then
    // those that name what these make of it (`from tests.real import check`, a function that
    // calls it). A fixture is used without an import, by any test in the conftest's folder.
    let mut weaker: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let edited = files.iter().filter(|f| changed.contains_key(&f.path));
    // One search for all of them: it reads every test file.
    let mixed = extended(root, &tracked, edited.flat_map(mixins).collect());
    for file in files.iter().filter(|f| changed.contains_key(&f.path)) {
        let mut names = weaker_helpers(file);
        // Nothing imports a new test file, unless it hides one of the same name.
        let hides = || {
            tracked
                .iter()
                .any(|p| *p != file.path && can_hide(&file.path, p))
        };
        if file.before.is_some() || !is_python_test(&file.path, &files) || hides() {
            names.extend(taking_over(file, &mixed));
        }
        names.extend(overriding(root, file));
        weaker.insert(file.path.clone(), names);
    }
    let mut known = BTreeSet::new();
    loop {
        weaker.retain(|path, names| {
            names.retain(|name| known.insert((path.clone(), name.clone())));
            !names.is_empty()
        });
        if weaker.is_empty() {
            break;
        }
        let mut found = BTreeSet::new();
        let mut words = BTreeSet::new();
        // `from tests.real import *` passes them all on without naming one, and so does `pytest_plugins`.
        let all = ["import *", "pytest_plugins"].map(str::to_string);
        let mut names = BTreeSet::from(all);
        for (path, weak) in &weaker {
            if let Some(folder) = path.strip_suffix("conftest.py") {
                let inside = tracked.iter().filter(|p| p.starts_with(folder));
                found.extend(naming(root, &inside.copied().collect::<Vec<_>>(), weak));
            }
            words.insert(module_word(path).to_string());
            names.extend(weak.iter().cloned());
        }
        let by_module: HashSet<String> = naming(root, &tracked, &words).into_iter().collect();
        let mut may_use = tracked.clone();
        may_use.retain(|path| by_module.contains(*path) || package_of(path, &weaker));
        found.extend(naming(root, &may_use, &names));
        let mut read = HashSet::new();
        for path in found {
            load_configs(&path, &mut files, &mut no_config, &load_if_present)?;
            if is_python_test(&path, &files) {
                python_tests.insert(path.clone());
            } else if !python::test_code(&path) {
                continue;
            }
            if !files.iter().any(|f| f.path == path) {
                files.push(load(&path)?);
            }
            read.insert(path);
        }
        let read: Vec<&ChangedFile> = files.iter().filter(|f| read.contains(&f.path)).collect();
        let next = crate::on_every_core(&read, |f| {
            let text = f.before.as_deref()?;
            Some((f.path.clone(), passes_on(&f.path, text, &weaker)))
        });
        weaker = next.into_iter().flatten().collect();
    }
    // The modules those import, then the ones these import base classes from, as far as
    // `crate::BASE_HOPS` reads them. `follow` is the files whose imports the next round reads:
    // each round is one hop, so a file is first followed with the most hops left.
    let mut loaded: HashSet<String> = files.iter().map(|f| f.path.clone()).collect();
    for path in &python_tests {
        if loaded.insert(path.clone()) {
            files.push(load(path)?);
        }
    }
    let warned_tests = &warned_tests - &python_tests;
    let read_imports = |start: BTreeSet<String>,
                        files: &mut Vec<ChangedFile>,
                        loaded: &mut HashSet<String>|
     -> Result<(), String> {
        let mut follow = start;
        let mut followed = BTreeSet::new();
        // The base classes each file is asked for, which it may only pass on (`tests/__init__.py`).
        let mut wanted: HashMap<String, BTreeSet<String>> = HashMap::new();
        for hop in 0..crate::BASE_HOPS {
            let sources: Vec<(&str, _)> = files
                .iter()
                .filter(|f| follow.contains(&f.path))
                .flat_map(|f| [(&f.path, &f.before), (&f.path, &f.after)])
                .filter_map(|(path, text)| Some((path.as_str(), python::module(text.as_deref()?))))
                .collect();
            python::parse_all(sources.iter().map(|(_, module)| module));
            let mut imported = BTreeSet::new();
            let mut bases = BTreeSet::new();
            let mut next = HashMap::new();
            for (path, module) in &sources {
                let paths = |i: &python::Import| crate::python_module_paths(path, &i.module);
                let base_imports = || module.base_imports(hop == 0);
                bases.extend(base_imports().flat_map(paths));
                let asked = wanted.get(*path).into_iter().flatten();
                let asked = asked.filter(|name| !module.defines_class(name));
                let passed: Vec<(&python::Import, &str)> = asked
                    .flat_map(|name| {
                        let from = module.imports().iter().filter(move |i| {
                            i.name == "*" || i.local == *name && !i.name.is_empty()
                        });
                        from.map(move |i| match i.name.as_str() {
                            "*" => (i, name.as_str()),
                            theirs => (i, theirs),
                        })
                    })
                    .chain(
                        base_imports()
                            .filter(|i| i.name != "*")
                            .map(|i| (i, i.name.as_str())),
                    )
                    .collect();
                for (import, name) in passed {
                    for from in paths(import) {
                        next.entry(from.clone())
                            .or_insert_with(BTreeSet::new)
                            .insert(name.to_string());
                        bases.insert(from);
                    }
                }
                // `helper.Base`
                let used = base_imports().filter(|i| i.name != "*");
                bases.extend(used.flat_map(|i| crate::python_module_paths(path, &i.as_module())));
                // A test file's other imports can hold skips and assertion helpers.
                if hop == 0 {
                    let from = module.imports().iter().filter(|i| !i.name.is_empty());
                    imported.extend(from.flat_map(paths));
                    // `helpers` in `import helpers` or `from tests import helpers` counts for the
                    // checks in it, so only as test code. A conftest.py needs no import.
                    let used = module
                        .imports()
                        .iter()
                        .flat_map(|i| crate::python_module_paths(path, &i.as_module()));
                    imported.extend(used.filter(|p| python::test_code(p)));
                    imported.extend(crate::conftests(path));
                }
            }
            imported.extend(bases.iter().cloned());
            for path in &imported {
                // A module may be a library's.
                if !loaded.contains(path)
                    && let Some(file) = load_if_present(path)
                {
                    files.push(file?);
                    loaded.insert(path.clone());
                }
            }
            // An imported module that is a test file has its own tests checked, base classes and all.
            let tests = imported
                .into_iter()
                .filter(|p| loaded.contains(p) && is_python_test(p, files));
            bases.extend(tests);
            followed.append(&mut follow);
            follow = &bases - &followed;
            wanted = next;
        }
        Ok(())
    };
    read_imports(python_tests, &mut files, &mut loaded)?;
    // A changed test class that no longer runs what it inherits: another file's may still.
    let mut others = inheritors(crate::less_used(&files), &mut files, &mut no_config)?;
    others.retain(|path| !loaded.contains(path));
    for path in &others {
        loaded.insert(path.clone());
        files.push(load(path)?);
    }
    read_imports(others, &mut files, &mut loaded)?;
    // The modules between those tests and the skips they use, on both sides.
    for path in &follow_skips {
        for (new, given) in [false, true].into_iter().zip(&given) {
            let module = sides.get(path, new);
            let imports = module.iter().flat_map(|m| m.imports());
            for import in imports.filter(|i| !i.name.is_empty()) {
                for from in crate::python_module_paths(path, &import.module) {
                    let mut get = |p: &str| sides.get(p, new);
                    crate::given_skips(&from, &import.name, &mut get, given);
                }
            }
        }
    }
    for (path, module) in sides.unchanged {
        // A broken test file blocks, which one that only stands on the way must not.
        if let Some(module) = module
            && !loaded.contains(&path)
            && (!is_python_test(&path, &files) || module.parses())
        {
            let text = Some(module.source.clone());
            files.push(ChangedFile {
                path: path.clone(),
                before: text.clone(),
                after: text,
            });
            loaded.insert(path);
        }
    }
    // What is read only for a case source or a helper's value can only warn, so a test file that
    // can't be read or parsed, or whose config or imports can't, is left out instead of blocking.
    for path in warned_tests {
        let read = files.len();
        let mut add = || -> Result<(), String> {
            for path in crate::python_config_paths(&path)
                .into_iter()
                .chain([path.clone()])
            {
                if !loaded.contains(&path)
                    && let Some(file) = load_if_present(&path)
                {
                    files.push(file?);
                    loaded.insert(path);
                }
            }
            read_imports(BTreeSet::from([path.clone()]), &mut files, &mut loaded)
        };
        let added = add().is_ok();
        let blocks = |f: &ChangedFile| {
            crate::python_names(&f.path, &files).map_or(true, |names| {
                let texts = [&f.before, &f.after].into_iter().flatten();
                names.is_test_file(&f.path)
                    && !texts.into_iter().all(|t| python::module(t).parses())
            })
        };
        if !added
            || files[read..]
                .iter()
                .any(|f| f.path.ends_with(".py") && blocks(f))
        {
            for file in files.drain(read..) {
                loaded.remove(&file.path);
            }
        }
    }
    // The test code that test code imports: a helper may be passed on by a package's
    // `__init__.py`, or call one from another module.
    let mut round: Vec<String> = loaded
        .iter()
        .filter(|p| p.ends_with(".py") && python::test_code(p))
        .cloned()
        .collect();
    // Most paths are guesses with no file there, and many files import the same modules.
    let mut tried = HashSet::new();
    for _ in 0..crate::BASE_HOPS {
        let read: HashSet<String> = round.drain(..).collect();
        let sources: Vec<(String, _)> = files
            .iter()
            .filter(|f| read.contains(&f.path))
            .flat_map(|f| [(&f.path, &f.before), (&f.path, &f.after)])
            .filter_map(|(path, text)| Some((path.clone(), python::module(text.as_deref()?))))
            .collect();
        python::parse_all(sources.iter().map(|(_, module)| module));
        for (path, module) in &sources {
            let imports = module.imports().iter();
            for path in imports
                .flat_map(|i| [i.module.clone(), i.as_module()])
                .flat_map(|m| crate::python_module_paths(path, &m))
                .filter(|p| python::test_code(p))
            {
                if !loaded.contains(&path)
                    && tried.insert(path.clone())
                    && let Some(file) = load_if_present(&path)
                {
                    files.push(file?);
                    loaded.insert(path.clone());
                    round.push(path);
                }
            }
        }
    }
    // A changed helper outside the test files (a Go file that imports "testing"): read its
    // folder, and every folder that reaches it through imports, whose tests it may now skip.
    // The search goes up the chain through helper packages in between (test -> y -> x).
    let mut helper_dirs = Vec::new();
    for path in changed.keys().filter(|p| is_go_file(p) && !is_test_file(p)) {
        if uses_testing(&load(path)?) {
            helper_dirs.push(package(path).to_string());
        }
    }
    let mut seen = BTreeSet::new();
    while let Some(dir) = helper_dirs.pop() {
        if !seen.insert(dir.clone()) {
            continue;
        }
        add_go_mods(&dir, &mut files, &mut modules, &load_if_present)?;
        if let Some(import) = parse::dir_import_path(&dir, &modules) {
            for importer in importers(root, &import)? {
                if is_test_file(&importer) {
                    todo.push(package(&importer).to_string());
                } else if uses_testing(&load(&importer)?) {
                    helper_dirs.push(package(&importer).to_string());
                }
            }
        }
        todo.push(dir);
    }

    // Folders to read every Go file of: the ones above, then the folders their testing code
    // imports from this module, found through go.mod.
    let mut done = BTreeSet::new();
    while let Some(dir) = todo.pop() {
        if !done.insert(dir.clone()) {
            continue;
        }
        add_go_mods(&dir, &mut files, &mut modules, &load_if_present)?;

        // Its Go files: on disk now, plus any the change deleted.
        let mut names: BTreeSet<String> = changed
            .keys()
            .filter(|p| is_go_file(p) && package(p) == dir)
            .cloned()
            .collect();
        match std::fs::read_dir(root.join(&dir)) {
            Ok(entries) => {
                for entry in entries {
                    let name = entry.map_err(|e| format!("could not list {dir}/: {e}"))?;
                    let name = name.file_name().to_string_lossy().to_string();
                    names.insert(if dir.is_empty() {
                        name
                    } else {
                        format!("{dir}/{name}")
                    });
                }
            }
            // The whole folder was deleted: the deletions are already listed.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("could not list {dir}/: {e}")),
        }
        for path in names.iter().filter(|p| is_go_file(p)) {
            if !files.iter().any(|f| &f.path == path) {
                files.push(load(path)?);
            }
        }

        // Follow the imports of files that use `testing`: only those can hold a helper that
        // skips a test, which keeps this from reading the whole module.
        // shortcut: a helper that takes an interface instead of a testing type, in a file that doesn't import "testing", isn't followed, see brain/maps/blind-spots.md
        for file in files
            .iter()
            .filter(|f| package(&f.path) == dir && is_go_file(&f.path))
        {
            let imports = imports(file);
            if imports.iter().any(|p| p == "testing") {
                todo.extend(
                    imports
                        .iter()
                        .filter_map(|p| parse::import_dir(p, &modules)),
                );
            }
        }
    }
    if let Some(ignored) = ignored {
        warnings.extend(git_state_warnings(base, head, pushed, &ignored?));
    }
    Ok((files, warnings))
}

/// The Python modules read to follow a skip through other modules (`crate::given_skips`).
struct Sides<'a> {
    root: &'a Path,
    /// The base and the current version of each changed one; None for a side it isn't on.
    changed: HashMap<String, [Option<Arc<python::Module>>; 2]>,
    /// The others asked for so far, the same on both sides; None if there is no such file.
    unchanged: BTreeMap<String, Option<Arc<python::Module>>>,
}

impl Sides<'_> {
    fn get(&mut self, path: &str, new: bool) -> Option<Arc<python::Module>> {
        if let Some(versions) = self.changed.get(path) {
            return versions[usize::from(new)].clone();
        }
        if let Some(module) = self.unchanged.get(path) {
            return module.clone();
        }
        // Another encoding still reads: a module that only stands on the way must not block.
        let bytes = std::fs::read(self.root.join(path)).ok();
        let text = bytes.map(|b| lf(String::from_utf8_lossy(&b).into_owned()));
        let module = text.map(|t| python::module(&t));
        self.unchanged.insert(path.to_string(), module.clone());
        module
    }
}

/// Loads the pytest configs above `path` that aren't loaded yet; `missing` remembers those that
/// don't exist.
fn load_configs(
    path: &str,
    files: &mut Vec<ChangedFile>,
    missing: &mut HashSet<String>,
    load: &dyn Fn(&str) -> Option<Result<ChangedFile, String>>,
) -> Result<(), String> {
    for config in crate::python_config_paths(path) {
        if !missing.contains(&config) && !files.iter().any(|f| f.path == config) {
            match load(&config) {
                Some(file) => files.push(file?),
                None => {
                    missing.insert(config);
                }
            }
        }
    }
    Ok(())
}

/// The word an import of the module at `path` has to hold: `helpers` for `tests/helpers.py`
/// and for `tests/helpers/__init__.py`.
fn module_word(path: &str) -> &str {
    let name = path.trim_end_matches(".py").trim_end_matches("/__init__");
    name.rsplit('/').next().unwrap_or(name)
}

/// Whether an import can find `a` or `b`: the same module, in one folder or one above the other.
fn can_hide(a: &str, b: &str) -> bool {
    let word = module_word(a);
    let folder = |path: &str| {
        let path = path.trim_end_matches(".py").trim_end_matches("/__init__");
        path[..path.len() - module_word(path).len()].to_string()
    };
    let (in_a, in_b) = (folder(a), folder(b));
    word == module_word(b) && (in_a.starts_with(&in_b) || in_b.starts_with(&in_a))
}

/// The files in `paths` that hold one of `words` (`python::mentions`). Not `git grep`, which
/// tries every word on every line: a new release of Django has thousands of them.
fn naming(root: &Path, paths: &[&str], words: &BTreeSet<String>) -> Vec<String> {
    if words.is_empty() {
        return Vec::new();
    }
    // A few words are searched for one by one; with many, each word of the file is looked up.
    let in_word = |c: char| c.is_alphanumeric() || c == '_';
    let (lookup, search): (Vec<&String>, Vec<&String>) = words
        .iter()
        .partition(|w| words.len() > 8 && !w.is_empty() && w.chars().all(in_word));
    let lookup: HashSet<&[u8]> = lookup.into_iter().map(|w| w.as_bytes()).collect();
    // Nearly every word of a file is told apart by its first byte or its length, far quicker than
    // by looking it up.
    let mut starts = [false; 256];
    for word in &lookup {
        starts[word[0] as usize] = true;
    }
    let shortest = lookup.iter().map(|w| w.len()).min().unwrap_or_default();
    let longest = lookup.iter().map(|w| w.len()).max().unwrap_or_default();
    let known = |word: &[u8]| {
        (shortest..=longest).contains(&word.len())
            && starts[word[0] as usize]
            && lookup.contains(word)
    };
    let found = crate::on_every_core(paths, |path| {
        let path = root.join(path);
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            // Deleted, so not a test any more. Anything else fails when the file is loaded.
            Err(e) => return e.kind() != std::io::ErrorKind::NotFound,
        };
        let text = String::from_utf8_lossy(&bytes);
        let names = search
            .iter()
            .any(|w| !python::mentions(&text, w).is_empty())
            || !lookup.is_empty()
                && match text.is_ascii() {
                    true => text
                        .as_bytes()
                        .split(|b| !b.is_ascii_alphanumeric() && *b != b'_')
                        .any(known),
                    false => text.split(|c| !in_word(c)).any(|w| known(w.as_bytes())),
                };
        // A link's target is read under its own name.
        names && !path.is_symlink()
    });
    let named = paths.iter().zip(found).filter(|(_, named)| *named);
    named.map(|(path, _)| path.to_string()).collect()
}

/// `crate::different` of the changed test code, with all test code that holds one of the names so
/// far. Not only what imports a changed file: a test can use both. None too if that is more than
/// `most` files.
fn different_names(
    root: &Path,
    tracked: &[&str],
    changed: &[&ChangedFile],
    most: usize,
) -> Option<BTreeSet<String>> {
    let side = |text: &Option<String>| text.as_deref().map(python::module);
    let mut files: crate::Versions = changed
        .iter()
        .map(|f| (f.path.as_str(), [side(&f.before), side(&f.after)]))
        .collect();
    let code = tracked.iter().copied().filter(|p| python::test_code(p));
    let code: Vec<&str> = code.collect();
    while files.len() <= most {
        let names: BTreeSet<String> = crate::different(&files)?.into_iter().collect();
        let left = code.iter().copied().filter(|p| !files.contains_key(p));
        let found: HashSet<String> = naming(root, &left.collect::<Vec<_>>(), &names)
            .into_iter()
            .collect();
        if found.is_empty() {
            return Some(names);
        }
        if files.len() + found.len() > most {
            return None;
        }
        for path in code.iter().filter(|p| found.contains(**p)) {
            let bytes = std::fs::read(root.join(path)).ok();
            let text = bytes.map(|b| lf(String::from_utf8_lossy(&b).into_owned()));
            files.insert(path, [side(&text), side(&text)]);
        }
    }
    None
}

/// Whether `path` is in the folder of a package in `weaker`, which it can import as `.`.
fn package_of(path: &str, weaker: &BTreeMap<String, BTreeSet<String>>) -> bool {
    let mut packages = weaker.keys().filter_map(|p| p.strip_suffix("__init__.py"));
    packages.any(|folder| path.starts_with(folder))
}

/// The names a changed test-code file gives now that its importers got from somewhere else before,
/// with what uses one in the file: everything in a new file, which can hide another
/// of the same name (`tests/a/h.py` for `tests/h.py`), and in one that was there a method that can
/// replace an inherited one, a class with other bases, and a function or import in the place of an
/// imported name.
fn taking_over(file: &ChangedFile, mixed: &BTreeSet<String>) -> BTreeSet<String> {
    let side = |text: &Option<String>| text.as_deref().map(python::module);
    let (before, Some(after)) = (side(&file.before), side(&file.after)) else {
        return BTreeSet::new();
    };
    if !python::test_code(&file.path) || file.before == file.after {
        return BTreeSet::new();
    }
    let Some(code) = after.code() else {
        return BTreeSet::new();
    };
    let names = |ids: Vec<&String>| -> BTreeSet<String> {
        let parts = ids.into_iter().flat_map(|id| id.split("::"));
        users(code, parts.map(str::to_string).collect())
    };
    let imports = |m: &python::Module| -> Vec<(String, String, String)> {
        let all = m.imports().iter().filter(|i| !i.name.is_empty());
        all.map(|i| (i.local.clone(), i.module.clone(), i.name.clone()))
            .collect()
    };
    let now = imports(&after);
    let Some(before) = before else {
        // Every name it assigns is in `sources`.
        let ids = code.functions.keys().chain(code.sources.keys());
        let ids = ids.chain(code.classes.keys());
        return names(ids.chain(now.iter().map(|(local, ..)| local)).collect());
    };
    let Some(old) = before.code() else {
        return BTreeSet::new();
    };
    let had = imports(&before);
    let imported = |name: &str| had.iter().any(|(local, ..)| local == name || local == "*");
    let new = code.functions.keys();
    let new = new.filter(|id| !old.functions.contains_key(*id));
    let functions = new.filter(|id| match id.rsplit_once("::") {
        Some((class, _)) => {
            old.classes.contains_key(class) && (!alone(&before, class) || mixed.contains(class))
        }
        None => imported(id),
    });
    let classes = code.classes.iter().filter(|(id, bases)| {
        old.classes
            .get(*id)
            .map_or(imported(id), |had| had != *bases)
    });
    let more = now.iter().filter(|i| !had.contains(i) && imported(&i.0));
    let ids = functions.chain(classes.map(|(id, _)| id));
    names(ids.chain(more.map(|(local, ..)| local)).collect())
}

/// Whether every base `class` had is a plain one, like `ABC` or `Generic[T]`: from the standard
/// library, and not unittest's. Then a new method in it replaces nothing by itself, only where
/// `class T(Extra, Base)` puts it before a base that has the check.
fn alone(before: &python::Module, class: &str) -> bool {
    let plain = |base: &String| {
        let mut imports = before.imports().iter();
        let from =
            imports.find(|i| python::in_import(base.split('[').next().unwrap_or(base), &i.local));
        from.is_some_and(|i| {
            python::in_standard_library(&i.module) && !i.module.starts_with("unittest")
        })
    };
    let bases = before.code().and_then(|old| old.classes.get(class));
    bases.is_some_and(|bases| bases.iter().all(plain))
}

/// The classes in a changed test-code file that are `alone` and got a new method.
fn mixins(file: &ChangedFile) -> BTreeSet<String> {
    let side = |text: &Option<String>| text.as_deref().map(python::module);
    let (Some(before), Some(after)) = (side(&file.before), side(&file.after)) else {
        return BTreeSet::new();
    };
    if !python::test_code(&file.path) || file.before == file.after {
        return BTreeSet::new();
    }
    let (Some(old), Some(new)) = (before.code(), after.code()) else {
        return BTreeSet::new();
    };
    let ids = new.functions.keys();
    ids.filter(|id| !old.functions.contains_key(*id))
        .filter_map(|id| Some(id.rsplit_once("::")?.0))
        .filter(|class| alone(&before, class))
        .map(str::to_string)
        .collect()
}

/// Those of `classes` that another class extends, in any test code.
fn extended(root: &Path, tracked: &[&str], classes: BTreeSet<String>) -> BTreeSet<String> {
    let code = tracked.iter().copied().filter(|p| python::test_code(p));
    let mut out = BTreeSet::new();
    for path in naming(root, &code.collect::<Vec<_>>(), &classes) {
        let bytes = std::fs::read(root.join(path)).unwrap_or_default();
        let text = String::from_utf8_lossy(&bytes);
        // `from tests.extra import Extra as E`
        let renamed = classes
            .iter()
            .filter(|c| text.contains(&format!("{c} as ")));
        out.extend(renamed.cloned());
        let headers = text.split("class ").skip(1);
        let bases = headers.filter_map(|h| h.split_once("):")?.0.split_once('('));
        for (_, bases) in bases {
            let named = classes.iter();
            out.extend(
                named
                    .filter(|c| !python::mentions(bases, c).is_empty())
                    .cloned(),
            );
        }
    }
    out
}

/// The names in a changed test-code file that can check less than before: functions that lost
/// an assertion or a call, or are gone, imports that are gone, classes that lost a base, and
/// what uses one of those in the file.
fn weaker_helpers(file: &ChangedFile) -> BTreeSet<String> {
    let Some(before) = file.before.as_deref().map(python::module) else {
        return BTreeSet::new();
    };
    let after = file.after.as_deref().map(python::module);
    if !python::test_code(&file.path) || file.before == file.after {
        return BTreeSet::new();
    }
    let Some(code) = before.code() else {
        return BTreeSet::new();
    };
    let new = after.as_ref().and_then(|m| m.code());
    let checks = |f: &python::Func| -> Vec<String> {
        let calls = f.calls.iter().filter(|c| c.checking);
        let calls = calls.map(|c| format!("{}()", c.callee));
        let late = f.late.iter().flat_map(|late| &late.checks);
        // What a fixture asks for can check something too.
        let asks = f
            .fakes
            .fixtures
            .iter()
            .filter(|_| f.text.contains("fixture"));
        let checks = f.checks.iter().cloned().chain(calls);
        checks
            .chain(late.chain(asks).map(|c| format!("around {c}")))
            .collect()
    };
    let lost = |old: Vec<String>, new: Vec<String>| {
        let count = |all: &[String], x: &String| all.iter().filter(|y| *y == x).count();
        old.iter().any(|x| count(&new, x) < count(&old, x))
    };
    let functions = code.functions.iter().filter(|(id, old)| {
        let new = new.and_then(|n| n.functions.get(*id));
        // `super().verify(x)` to `super().verify(3)`: the same call, on other values.
        let values = || {
            new.is_some_and(|new| {
                let parents = old.calls.iter();
                let mut parents = parents.filter_map(|c| c.callee.strip_prefix("super()."));
                new.text != old.text
                    && parents.any(|name| !python::hands_on(&new.text, &old.text, name))
            })
        };
        lost(checks(old), new.map_or(Vec::new(), checks))
            || new.is_some_and(|new| new.skips > old.skips)
            || values()
    });
    let classes = code.classes.iter().filter(|(id, old)| {
        let new = new.and_then(|n| n.classes.get(*id)).cloned();
        lost(old.to_vec(), new.unwrap_or_default())
    });
    let imports = before.imports().iter().filter(|old| {
        let new = after.as_ref().map_or(&[][..], |m| m.imports());
        let same = |i: &python::Import| {
            (&i.module, &i.name, &i.local) == (&old.module, &old.name, &old.local)
        };
        let paths = crate::python_module_paths(&file.path, &old.module);
        paths.iter().any(|p| python::test_code(p)) && !new.iter().any(same)
    });
    // `Base::`, or the module itself, that no longer uses an autouse fixture: with the fixtures it
    // had, since an importer names those. A conftest.py's is `shared_fixtures`' business too.
    let around = code.around.iter().filter(|(id, old)| {
        let new = new.and_then(|n| n.around.get(*id));
        lost(
            old.fixtures.clone(),
            new.map_or(Vec::new(), |a| a.fixtures.clone()),
        )
    });
    // And those that skip or drop the tests of the classes that extend them.
    let marks = new.into_iter().flat_map(|n| &n.class_skips);
    let marks = marks.filter(|(id, skips)| code.class_skips.get(*id) != Some(skips));
    let marks = marks.map(|(id, _)| id);
    let classes_now = after.as_ref().map_or(&[][..], |m| m.classes());
    let drops = before.classes().iter().filter(|old| {
        let mut same = classes_now.iter().filter(|c| c.name == old.name);
        same.any(|c| {
            let mut names = c.dropped.iter();
            names.any(|name| name.starts_with("test") && !old.dropped.contains(name))
        })
    });
    let drops = drops.map(|c| &c.name);
    // What uses a function or class that skips now without calling it: `side_effect=refuse`, a fake
    // that the code under test calls, `raise MissingRow` after its base became `SkipTest`.
    let gained = new.into_iter().flat_map(|n| {
        let functions = n.functions.iter().filter(|(id, f)| {
            let old = code.functions.get(*id);
            let was = old.map_or((0, 0), |f| (f.skips, f.strips));
            f.skips > was.0 || f.strips > was.1
        });
        let classes = n.classes.iter().filter(|(id, bases)| {
            let skips = |b: &String| python::skip_exception(b);
            let old = code.classes.get(*id);
            bases.iter().any(skips) && !old.is_some_and(|b| b.iter().any(skips))
        });
        let names = functions.map(|(id, _)| id).chain(classes.map(|(id, _)| id));
        let decorated = n.wraps.iter().filter(|(id, around)| {
            n.classes.contains_key(*id) && code.wraps.get(*id) != Some(around)
        });
        let assigned = n.sources.iter().filter(|(id, source)| {
            !id.contains("::")
                && source
                    .names()
                    .iter()
                    .any(|name| python::skip_exception(name))
                && code.sources.get(*id) != Some(source)
        });
        let names = names.chain(decorated.map(|(id, _)| id));
        names.chain(assigned.map(|(id, _)| id))
    });
    let gained = gained.flat_map(|id| id.split("::"));
    let mut gained: BTreeSet<String> = gained.map(str::to_string).collect();
    loop {
        let before = gained.len();
        if before == 0 {
            break;
        }
        let names = |text: &str| gained.iter().any(|n| !python::mentions(text, n).is_empty());
        let now = new.into_iter().flat_map(|n| &n.functions);
        let users = code.functions.iter().chain(now);
        let users = users.filter(|(_, f)| names(&f.text));
        let more: Vec<&str> = users.flat_map(|(id, _)| id.split("::")).collect();
        gained.extend(more.into_iter().map(str::to_string));
        if gained.len() == before {
            break;
        }
    }
    let ids = functions.map(|(id, _)| id).chain(classes.map(|(id, _)| id));
    let ids = ids.chain(marks).chain(drops);
    let ids = ids.chain(around.flat_map(|(id, old)| old.fixtures.iter().chain([id])));
    let names = ids
        .flat_map(|id| id.split("::"))
        .chain(imports.map(|i| i.local.as_str()))
        .chain(gained.iter().map(String::as_str));
    users(code, names.map(str::to_string).collect())
}

/// The fixtures a changed conftest.py has now and one above it may have too, so that the tests in
/// its folder get this one.
fn overriding(root: &Path, file: &ChangedFile) -> BTreeSet<String> {
    let side = |text: &Option<String>| text.as_deref().map(python::module);
    let (before, Some(after)) = (side(&file.before), side(&file.after)) else {
        return BTreeSet::new();
    };
    if !file.path.ends_with("conftest.py") || file.before == file.after {
        return BTreeSet::new();
    }
    let had = before.as_ref().and_then(|m| m.code());
    let mut names: BTreeSet<String> = after.code().map_or(BTreeSet::new(), |code| {
        let functions = code.functions.iter();
        let new = functions.filter(|(id, f)| {
            f.text.contains("fixture") && !had.is_some_and(|h| h.functions.contains_key(*id))
        });
        new.map(|(id, _)| id.clone()).collect()
    });
    if !names.is_empty() {
        let above = crate::conftests(&file.path).into_iter();
        let above = above.filter(|p| *p != file.path);
        let above = above.filter_map(|p| std::fs::read_to_string(root.join(p)).ok());
        let above: String = above.collect();
        names.retain(|name| !python::mentions(&above, name).is_empty());
    }
    names
}

/// The names the changed module at `path` gives with more skips than before: its own, and those
/// it now imports from somewhere else.
fn gained_skips(
    path: &str,
    is_test: bool,
    sides: &mut Sides,
    given: &[crate::GivenSkips; 2],
) -> BTreeSet<String> {
    let Some(new) = sides.get(path, true) else {
        return BTreeSet::new();
    };
    let old = sides.get(path, false);
    let mut names: BTreeSet<String> = new.skips().map(|(name, _)| name.clone()).collect();
    for import in new.imports().iter().filter(|i| !i.name.is_empty()) {
        let same = |i: &python::Import| {
            (&i.module, &i.name, &i.local) == (&import.module, &import.name, &import.local)
        };
        // Not one the module replaced before: `from app.a import need`, then its own `def need`.
        if old.iter().any(|m| m.imports_left(&import.local).any(same)) {
            continue;
        }
        if import.name != "*" {
            names.insert(import.local.clone());
            continue;
        }
        for from in crate::python_module_paths(path, &import.module) {
            let from = crate::given_skips(&from, "*", &mut |p| sides.get(p, true), &given[1]);
            names.extend(from.keys().cloned());
        }
    }
    let mut skips = |name: &str, new| {
        let given = &given[usize::from(new)];
        let found = crate::given_skips(path, name, &mut |p| sides.get(p, new), given);
        found.get(name).copied()
    };
    // Nothing imports a test to call it.
    names.retain(|name| {
        name != python::WHOLE_MODULE
            && !(is_test && name.starts_with("test"))
            && skips(name, true) > skips(name, false)
    });
    names
}

/// The names of `from` that the file at `path` imports, as it calls them.
fn imported_from(
    path: &str,
    source: &str,
    from: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for import in python::module(source).imports() {
        for given in crate::python_module_paths(path, &import.module)
            .iter()
            .filter_map(|p| from.get(p))
        {
            if import.name == "*" {
                names.extend(given.iter().cloned());
            } else if given.contains(&import.name) {
                names.insert(import.local.clone());
            }
        }
    }
    names
}

/// The names an importer passes on from the classes in `from`: the ones it imports, and its own
/// classes that inherit one.
fn inheriting(
    path: &str,
    module: &python::Module,
    from: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeSet<String> {
    let given = |module: &str| {
        let paths = crate::python_module_paths(path, module);
        let found: Vec<&String> = paths.iter().filter_map(|p| from.get(p)).flatten().collect();
        found
    };
    let mut names = BTreeSet::new();
    // As it writes them: `helper.PayMixin` too.
    let mut bases = BTreeSet::new();
    for import in module.imports() {
        for name in given(&import.module) {
            if import.name == "*" {
                names.insert(name.clone());
            } else if import.name == *name {
                names.insert(import.local.clone());
            }
        }
        for name in given(&import.as_module()) {
            bases.insert(format!("{}.{name}", import.local));
        }
    }
    bases.extend(names.iter().cloned());
    loop {
        let before = bases.len();
        for class in module.classes() {
            if class.bases.iter().any(|b| bases.contains(b)) {
                bases.insert(class.name.clone());
            }
        }
        if bases.len() == before {
            break;
        }
    }
    names.extend(bases.into_iter().filter(|b| !b.contains('.')));
    names
}

/// What an importer makes of the names in `weaker`: the ones it imports, and what uses them.
fn passes_on(
    path: &str,
    source: &str,
    weaker: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeSet<String> {
    let module = python::module(source);
    let names_in = |module: &str| -> Vec<&String> {
        let paths = crate::python_module_paths(path, module);
        let found = paths.iter().filter_map(|p| weaker.get(p));
        found.flatten().collect()
    };
    let mut names = BTreeSet::new();
    for conftest in crate::conftests(path) {
        names.extend(weaker.get(&conftest).into_iter().flatten().cloned());
    }
    if !names.is_empty() {
        // Needed below anyway, and one parse answers both.
        module.code();
    }
    for import in module.imports() {
        // `helpers.check()`: the function's own name is enough for `users`.
        names.extend(names_in(&import.as_module()).into_iter().cloned());
        let from = names_in(&import.module);
        if import.name == "*" {
            names.extend(from.into_iter().cloned());
        } else if from.contains(&&import.name) {
            names.insert(import.local.clone());
        }
    }
    if names.is_empty() {
        return names;
    }
    module.code().map_or(BTreeSet::new(), |c| users(c, names))
}

/// `names`, and the functions and classes of a file that call or extend one of them, however
/// deep. By name alone, which finds too many rather than too few: the rules then follow the
/// calls themselves.
fn users(code: &python::Code, names: BTreeSet<String>) -> BTreeSet<String> {
    let mut used_by: HashMap<&str, Vec<&str>> = HashMap::new();
    for (id, f) in &code.functions {
        for call in &f.calls {
            let callee = call.callee.rsplit('.').next().unwrap_or(&call.callee);
            used_by.entry(callee).or_default().push(id);
        }
        let asks = f
            .fakes
            .fixtures
            .iter()
            .filter(|_| f.text.contains("fixture"));
        for name in asks {
            used_by.entry(name).or_default().push(id);
        }
    }
    for (name, id) in &code.renamed {
        let function = id.rsplit("::").next().unwrap_or(id);
        used_by.entry(function).or_default().push(name);
    }
    for (id, bases) in &code.classes {
        for base in bases {
            // `base.Base`
            used_by.entry(python::last(base)).or_default().push(id);
        }
    }
    let mut todo: Vec<String> = names.iter().cloned().collect();
    let mut out = names;
    while let Some(name) = todo.pop() {
        for id in used_by.get(name.as_str()).into_iter().flatten() {
            for part in id.split("::") {
                if out.insert(part.to_string()) {
                    todo.push(part.to_string());
                }
            }
        }
    }
    // Nothing imports a test to call it.
    out.retain(|name| !name.starts_with("test") && !name.is_empty() && name != "*");
    out
}

/// The functions of a changed test-code file that return a value in another way than before, or are
/// gone, and what uses one of those in the file. `rules::changed_answers` decides, once the tests
/// that call them are read.
fn other_answers(file: &ChangedFile) -> BTreeSet<String> {
    let (Some(before), Some(after)) = (&file.before, &file.after) else {
        return BTreeSet::new();
    };
    if !python::test_code(&file.path) || before == after {
        return BTreeSet::new();
    }
    let (before, after) = (python::module(before), python::module(after));
    let (Some(before), Some(after)) = (before.code(), after.code()) else {
        return BTreeSet::new();
    };
    let other = before.functions.iter().filter(|(id, old)| {
        let new = after.functions.get(*id);
        !new.is_some_and(|new| answers::same_code(&old.text, &new.text))
            && answers::gives_value(&old.text)
    });
    let names = other.flat_map(|(id, _)| id.split("::"));
    users(before, names.map(str::to_string).collect())
}

/// The functions and assigned names of a test-code file that may make fewer cases than before,
/// and those that use one, however deep. `rules::shrunk_sources` decides, once the tests that
/// use them are read.
fn smaller_sources(file: &ChangedFile) -> BTreeSet<String> {
    let (Some(before), Some(after)) = (&file.before, &file.after) else {
        return BTreeSet::new();
    };
    if !python::test_code(&file.path) || before == after {
        return BTreeSet::new();
    }
    let (before, after) = (python::module(before), python::module(after));
    let (Some(before), Some(after)) = (before.code(), after.code()) else {
        return BTreeSet::new();
    };
    let mut todo: Vec<&str> = Vec::new();
    let mut users: HashMap<&str, Vec<&str>> = HashMap::new();
    for (id, old) in &before.sources {
        for name in old.names() {
            users.entry(name).or_default().push(id);
        }
        let new = after.sources.get(id);
        let (entries, gates) = old.written();
        if new.is_some_and(|new| new.written().0 < entries || new.written().1 > gates) {
            todo.push(id);
        }
    }
    let mut names: HashSet<&str> = todo.iter().copied().collect();
    while let Some(name) = todo.pop() {
        for user in users.get(name).into_iter().flatten() {
            if names.insert(user) {
                todo.push(user);
            }
        }
    }
    // A method or a test is no source another file can name.
    let plain = |n: &&str| !n.contains("::") && !n.starts_with("test") && n.is_ascii();
    names
        .into_iter()
        .filter(plain)
        .map(str::to_string)
        .collect()
}

/// The files in `tests` whose `from` imports lead to one of `matters`, the changed files that can
/// make a difference, within `crate::BASE_HOPS`. The others read the same before and after the
/// change, so nothing in them can be a finding, and a common module name (`const`, `utils`)
/// matches thousands of them.
/// Only the text is searched, which is far quicker than parsing.
fn reaching(
    root: &Path,
    tests: BTreeSet<String>,
    changed: &BTreeMap<String, String>,
    matters: &BTreeSet<&String>,
) -> BTreeSet<String> {
    let mut importers: HashMap<String, Vec<String>> = HashMap::new();
    let mut seen: HashSet<String> = tests.iter().cloned().collect();
    let mut round: Vec<String> = tests.iter().cloned().collect();
    for _ in 0..crate::BASE_HOPS {
        let found = crate::on_every_core(&round, |path| -> HashSet<String> {
            // A file that can't be read is only skipped here; one that a changed test needs is
            // read again below, and that fails.
            let bytes = std::fs::read(root.join(path)).unwrap_or_default();
            python::mentioned_imports(&String::from_utf8_lossy(&bytes))
                .iter()
                .flat_map(|(module, _)| crate::python_module_paths(path, module))
                // Most paths are guesses with no file there, such as a library's modules.
                .filter(|module| changed.contains_key(module) || root.join(module).is_file())
                .collect()
        });
        let mut next = Vec::new();
        for (path, modules) in round.iter().zip(found) {
            for module in modules {
                // One that matters makes a difference by itself; any other, changed or not, still
                // passes on what it imports.
                if !matters.contains(&module) && seen.insert(module.clone()) {
                    next.push(module.clone());
                }
                importers.entry(module).or_default().push(path.clone());
            }
        }
        round = next;
    }
    let mut reached = BTreeSet::new();
    let mut todo: Vec<&String> = matters.iter().copied().collect();
    while let Some(path) = todo.pop() {
        for importer in importers.get(path).into_iter().flatten() {
            if reached.insert(importer.clone()) {
                todo.push(importer);
            }
        }
    }
    &tests & &reached
}

/// Loads the go.mod files from `dir` up to the repo root that aren't loaded yet (`load` gives
/// None where there is none), and records
/// the modules they declare as (folder, module path).
fn add_go_mods(
    dir: &str,
    files: &mut Vec<ChangedFile>,
    modules: &mut Vec<(String, String)>,
    load: &dyn Fn(&str) -> Option<Result<ChangedFile, String>>,
) -> Result<(), String> {
    let mut up = Some(dir);
    while let Some(folder) = up {
        let path = if folder.is_empty() {
            "go.mod".to_string()
        } else {
            format!("{folder}/go.mod")
        };
        if !files.iter().any(|f| f.path == path)
            && let Some(file) = load(&path)
        {
            let file = file?;
            for text in [&file.before, &file.after].into_iter().flatten() {
                if let Some(module) = parse::module_path(text) {
                    modules.push((folder.to_string(), module));
                }
            }
            files.push(file);
        }
        up = (!folder.is_empty()).then(|| package(folder));
    }
    Ok(())
}

/// The import paths of both versions of a Go file. A version that won't parse adds none;
/// `check` blocks it.
fn imports(file: &ChangedFile) -> Vec<String> {
    [&file.before, &file.after]
        .into_iter()
        .flatten()
        .flat_map(|text| parse::imports(text).unwrap_or_default())
        .collect()
}

/// Whether either version of a Go file imports "testing".
fn uses_testing(file: &ChangedFile) -> bool {
    imports(file).iter().any(|path| path == "testing")
}

/// The tracked Go files that import `import` (by its quoted path).
fn importers(root: &Path, import: &str) -> Result<Vec<String>, String> {
    git_grep(root, &["-F", "-e", &format!("\"{import}\""), "--", "*.go"])
}

/// The tracked files `git grep -l` finds with these arguments.
fn git_grep(root: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .current_dir(root)
        .args(GIT_FLAGS)
        .args(["grep", "-l", "-z"])
        .args(args)
        .output()
        .map_err(|e| format!("could not run git: {e}"))?;
    // git grep exits 1 when nothing matches, which is fine; anything else is an error.
    match out.status.code() {
        Some(0) | Some(1) => Ok(String::from_utf8_lossy(&out.stdout)
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect()),
        _ => Err(format!(
            "`git grep` failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    #[test]
    fn many_words_are_found_as_whole_words() {
        let dir = std::env::temp_dir().join(format!("testguard-naming-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let files = [
            ("plain.py", "x = word_3(1)\n"),
            ("first.py", "word_3"),
            ("quoted.py", "# “word_3” é\n"),
            ("longer.py", "x = word_33 + a_word_3 + word_3é\n"),
            ("other.py", "word = 3\n"),
        ];
        for (name, text) in files {
            std::fs::write(dir.join(name), text).unwrap();
        }
        // Up to 8 are searched for one by one.
        let words = (0..12).map(|i| format!("word_{i}")).collect();
        let paths = files.map(|(name, _)| name);
        let found = super::naming(&dir, &paths, &words);
        assert_eq!(found, ["plain.py", "first.py", "quoted.py"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn process_filters_and_custom_lfs_count() {
        let dir = std::env::temp_dir().join(format!("testguard-filters-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .current_dir(&dir)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        let config = || {
            let out = Command::new("git")
                .current_dir(&dir)
                .args(["config", "--get-regexp", r"^filter\."])
                .output()
                .unwrap();
            String::from_utf8(out.stdout).unwrap()
        };
        git(&["init", "-q"]);
        std::fs::write(dir.join("a_test.go"), "package a\n").unwrap();
        std::fs::write(dir.join("b_test.go"), "package a\n").unwrap();
        std::fs::write(
            dir.join(".git/info/attributes"),
            "a_test.go filter=hide\nb_test.go filter=lfs\n",
        )
        .unwrap();
        // The standard LFS filter is left out.
        git(&["config", "filter.lfs.clean", "git-lfs clean -- %f"]);
        git(&["config", "filter.lfs.process", "git-lfs filter-process"]);
        assert!(super::filtered_files(&dir, &config()).unwrap().is_empty());
        // A process-only filter counts, and so does LFS with a custom command.
        git(&["config", "filter.hide.process", "hide-it"]);
        git(&["config", "filter.lfs.process", "hide-it"]);
        let mut files = super::filtered_files(&dir, &config()).unwrap();
        files.sort();
        assert_eq!(files, ["a_test.go", "b_test.go"]);
        // The in-process config read sees what git does, `config.worktree` included.
        git(&["config", "extensions.worktreeConfig", "true"]);
        git(&["config", "--worktree", "core.sparseCheckout", "true"]);
        let seen = super::filter_and_sparse_config(&gix::open(&dir).unwrap());
        assert!(seen.contains("filter.hide.process hide-it\n"), "{seen}");
        assert!(seen.contains("core.sparsecheckout true\n"), "{seen}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
