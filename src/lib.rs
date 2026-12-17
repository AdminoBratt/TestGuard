//! testguard: blocks changes that make tests pass by weakening the tests.
//!
//! `check` and the modules it calls are pure (ADR 0004); `diff` and `main.rs` do the I/O.

use std::collections::HashMap;

mod config;
pub mod diff;
pub mod eval;
mod parse;
mod rules;

/// One file the checks read: its path from the repo root and its text before and after.
/// `None` means the file did not exist on that side. Besides changed test files and changed
/// protected files (`rules::protected`) this holds context, changed or not: the other Go files
/// of their packages, the packages they import from the same module, and the `go.mod` files
/// that say where those packages are, and the root `testguard.toml` if there is one.
pub struct ChangedFile {
    pub path: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

/// Something that weakened the tests, and what to do about it.
pub struct Finding {
    pub path: String,
    pub message: String,
}

/// Only Go test files are checked for now (ADR 0006).
pub fn is_test_file(path: &str) -> bool {
    path.ends_with("_test.go")
}

/// Any Go source file, test or not: where helpers can live.
pub fn is_go_file(path: &str) -> bool {
    path.ends_with(".go")
}

/// A Go module file, which maps import paths to folders.
pub fn is_go_mod(path: &str) -> bool {
    path == "go.mod" || path.ends_with("/go.mod")
}

/// Runs every rule over a set of files (see `ChangedFile`), then drops the findings in paths
/// the base's `testguard.toml` ignores. Findings come in input order.
pub fn check(files: &[ChangedFile]) -> Vec<Finding> {
    let mut findings = rules::changed_protected_files(files);
    // The base version, so an agent's edit to the list can't silence anything before a human
    // has merged it (ADR 0015). A list that can't be read ignores nothing and blocks.
    let base_config = files
        .iter()
        .find(|f| f.path == config::PATH)
        .and_then(|f| f.before.as_deref());
    let ignored = match base_config.map(config::ignored) {
        Some(Err(e)) => {
            findings.push(Finding {
                path: config::PATH.to_string(),
                message: format!(
                    "the base version can't be read ({e}), so testguard ignores nothing and \
                     blocks. A human must fix it on the base branch."
                ),
            });
            Vec::new()
        }
        Some(Ok(list)) => list,
        None => Vec::new(),
    };
    let mut before = Vec::new();
    let mut after = Vec::new();
    for file in files.iter().filter(|f| is_go_file(&f.path)) {
        let old = parse_version(&file.path, file.before.as_deref(), "base", &mut findings);
        let new = parse_version(&file.path, file.after.as_deref(), "changed", &mut findings);
        // If either side won't parse, that file is already blocked; comparing half of it
        // would only add noise like "every test was deleted".
        if let (Ok(old), Ok(new)) = (old, new) {
            before.extend(old);
            after.extend(new);
        }
    }
    let modules = |side: fn(&ChangedFile) -> Option<&String>| -> Vec<(String, String)> {
        files
            .iter()
            .filter(|f| is_go_mod(&f.path))
            .filter_map(|f| {
                Some((
                    rules::package(&f.path).to_string(),
                    parse::module_path(side(f)?)?,
                ))
            })
            .collect()
    };
    let before = tests_in(&before, &modules(|f| f.before.as_ref()));
    let after = tests_in(&after, &modules(|f| f.after.as_ref()));
    findings.extend(rules::deleted_tests(&before, &after));
    findings.extend(rules::dropped_assertions(&before, &after));
    findings.extend(rules::added_skips(&before, &after));
    findings.extend(rules::test_main_never_runs(&before, &after));
    // The rules above saw every file, so a helper in an ignored folder still counts for the
    // tests outside it. The config itself is never ignored.
    findings.retain(|f| f.path == config::PATH || !config::is_ignored(&f.path, &ignored));
    findings
}

/// One version of a test file, parsed.
struct Parsed {
    path: String,
    build: String,
    build_key: String,
    file: parse::GoFile,
}

/// One version of a file (`None` if it doesn't exist on that side), or `Err` plus a
/// blocking finding if it won't parse.
fn parse_version(
    path: &str,
    source: Option<&str>,
    version: &str,
    findings: &mut Vec<Finding>,
) -> Result<Option<Parsed>, ()> {
    let Some(source) = source else {
        return Ok(None);
    };
    match parse::go_file(source) {
        Ok(file) => Ok(Some(Parsed {
            path: path.to_string(),
            build: parse::build_constraints(path, source),
            build_key: parse::build_key(path, source),
            file,
        })),
        Err(e) => {
            findings.push(Finding {
                path: path.to_string(),
                message: format!(
                    "the {version} version can't be parsed ({e}), so testguard can't tell \
                     which tests changed and blocks. Fix the syntax so the file parses."
                ),
            });
            Err(())
        }
    }
}

/// The tests in one side's parsed files. Whether a helper skips and whether a type is a
/// testify suite depend on other files and packages, so that is settled here.
fn tests_in(files: &[Parsed], modules: &[(String, String)]) -> Vec<rules::Test> {
    let helpers = skip_helpers(files, modules);
    let mut tests = Vec::new();
    for file in files.iter().filter(|f| is_test_file(&f.path)) {
        let dir = rules::package(&file.path);
        let suites: Vec<&String> = files
            .iter()
            .filter(|f| rules::package(&f.path) == dir)
            .flat_map(|f| &f.file.suites)
            .collect();
        for t in &file.file.tests {
            if t.suite.as_ref().is_some_and(|s| !suites.contains(&s)) {
                continue;
            }
            // Calls to funcs that skip, each marked whether it skips for sure: the call
            // always runs and so does the helper's skip. A helper named like a skip that
            // testguard can't read is taken at its name.
            let helper_skips: Vec<bool> = t
                .helper_calls
                .iter()
                .filter_map(|(callee, hard, named)| {
                    let helper = resolve(file, callee, files, modules);
                    match (helper.and_then(|h| helpers.get(&h).copied()), named) {
                        (Some(helper_hard), _) => Some(*hard && helper_hard),
                        (None, true) => Some(*hard),
                        (None, false) => None,
                    }
                })
                .collect();
            tests.push(rules::Test {
                path: file.path.clone(),
                build: file.build.clone(),
                build_key: file.build_key.clone(),
                name: t.name.clone(),
                body: t.body.clone(),
                assertions: t.assertions,
                skips: t.skips + helper_skips.len(),
                hard_skips: t.hard_skips + helper_skips.iter().filter(|hard| **hard).count(),
                reaches_run: t.reaches_run,
            });
        }
    }
    tests
}

/// Every func that skips whoever calls it, as `folder::name`: it makes a skip call, or calls
/// another such func, in any package (followed until nothing new turns up). The value says
/// whether it skips every time it runs: a skip, or a call to such a helper, outside any `if`,
/// loop or switch in it.
fn skip_helpers(files: &[Parsed], modules: &[(String, String)]) -> HashMap<String, bool> {
    let mut helpers: HashMap<String, bool> = HashMap::new();
    for f in files {
        for (name, hard) in &f.file.skippers {
            *helpers
                .entry(key(rules::package(&f.path), name))
                .or_default() |= hard;
        }
    }
    loop {
        let mut changed = false;
        for file in files {
            for (caller, callee, call_hard) in &file.file.calls {
                let Some(&callee_hard) = resolve(file, callee, files, modules)
                    .as_ref()
                    .and_then(|h| helpers.get(h))
                else {
                    continue;
                };
                let hard = *call_hard && callee_hard;
                let caller = key(rules::package(&file.path), caller);
                // New, or found to skip every time after all; `true` never goes back.
                let old = helpers.get(&caller).copied();
                if old != Some(true) && old != Some(hard) {
                    helpers.insert(caller, hard);
                    changed = true;
                }
            }
        }
        if !changed {
            return helpers;
        }
    }
}

/// A func's name with its folder, so two packages' `setup` funcs stay apart.
fn key(dir: &str, name: &str) -> String {
    format!("{dir}::{name}")
}

/// The `folder::name` a call in `file` reaches: its own folder for a plain call, the imported
/// package's folder (found through go.mod) for `pkg.Name(...)`. None if it leaves the repo.
fn resolve(
    file: &Parsed,
    callee: &parse::Callee,
    files: &[Parsed],
    modules: &[(String, String)],
) -> Option<String> {
    let Some(qualifier) = &callee.package else {
        return Some(key(rules::package(&file.path), &callee.name));
    };
    file.file.imports.iter().find_map(|(alias, path)| {
        let dir = parse::import_dir(path, modules)?;
        // Without an alias, an import is known by its package clause, not its folder name.
        let named = match alias {
            Some(alias) => alias == qualifier,
            None => files
                .iter()
                .any(|f| rules::package(&f.path) == dir && &f.file.package == qualifier),
        };
        named.then(|| key(&dir, &callee.name))
    })
}

/// The findings as plain text, one per line. Empty when there are none.
pub fn render(findings: &[Finding]) -> String {
    findings
        .iter()
        .map(|f| format!("{}: {}\n", f.path, f.message))
        .collect()
}
