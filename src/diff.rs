//! Asks git which test files changed since the base branch, and reads both versions.
//! Every failure is an `Err`, never a silently skipped file (ADR 0001).

use crate::rules::package;
use crate::{ChangedFile, is_test_file};
use std::path::Path;
use std::process::Command;

/// Runs git in `dir` and returns what it printed, or an error that says what failed.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .current_dir(dir)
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
    std::fs::read_to_string(root.join(path)).map_err(|e| format!("could not read {path}: {e}"))
}

/// The test files that differ between the merge base with `base` and the working tree,
/// committed or not, including new untracked files.
pub fn changed_files(base: &str) -> Result<Vec<ChangedFile>, String> {
    let root = git(Path::new("."), &["rev-parse", "--show-toplevel"])?;
    let root = Path::new(root.trim());
    let merge_base = git(root, &["merge-base", "HEAD", base])?;
    let merge_base = merge_base.trim();

    // -z: NUL-separated pairs of status letter and path. --no-renames: a rename is a
    // delete plus an add, and the deleted-test rule decides what counts as a rename.
    let status = git(
        root,
        &["diff", "--name-status", "--no-renames", "-z", merge_base],
    )?;
    let mut fields = status.split('\0').filter(|s| !s.is_empty());
    let mut files = Vec::new();
    while let (Some(kind), Some(path)) = (fields.next(), fields.next()) {
        if !is_test_file(path) {
            continue;
        }
        let before = match kind {
            "A" => None,
            _ => Some(git(root, &["show", &format!("{merge_base}:{path}")])?),
        };
        let after = match kind {
            "D" => None,
            _ => Some(read(root, path)?),
        };
        files.push(ChangedFile {
            path: path.to_string(),
            before,
            after,
        });
    }

    let untracked = git(root, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    for path in untracked.split('\0').filter(|p| is_test_file(p)) {
        files.push(ChangedFile {
            path: path.to_string(),
            before: None,
            after: Some(read(root, path)?),
        });
    }
    // The other test files in the same folders, unchanged: they can hold the helpers and
    // suite types the changed files use.
    let mut dirs: Vec<String> = files.iter().map(|f| package(&f.path).to_string()).collect();
    dirs.sort();
    dirs.dedup();
    for dir in dirs {
        let entries = match std::fs::read_dir(root.join(&dir)) {
            Ok(entries) => entries,
            // The whole folder was deleted: no siblings, and the deletions are already listed.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("could not list {dir}/: {e}")),
        };
        for entry in entries {
            let name = entry
                .map_err(|e| format!("could not list {dir}/: {e}"))?
                .file_name()
                .to_string_lossy()
                .to_string();
            let path = if dir.is_empty() {
                name
            } else {
                format!("{dir}/{name}")
            };
            if is_test_file(&path) && !files.iter().any(|f| f.path == path) {
                let text = read(root, &path)?;
                files.push(ChangedFile {
                    path,
                    before: Some(text.clone()),
                    after: Some(text),
                });
            }
        }
    }
    Ok(files)
}
