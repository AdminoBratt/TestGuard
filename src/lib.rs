//! testguard: blocks changes that make tests pass by weakening the tests.
//!
//! `check` and the modules it calls are pure (ADR 0004); `diff` and `main.rs` do the I/O.

pub mod diff;
mod parse;
mod rules;

/// One changed file: its path from the repo root and its text before and after.
/// `None` means the file did not exist on that side.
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

/// Runs every rule over a set of changed files. Findings come in input order.
/// Unchanged test files from the same folders may be included (same text on both sides):
/// they hold helpers and suite types the changed files use.
pub fn check(files: &[ChangedFile]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut before = Vec::new();
    let mut after = Vec::new();
    for file in files.iter().filter(|f| is_test_file(&f.path)) {
        let old = parse_version(&file.path, file.before.as_deref(), "base", &mut findings);
        let new = parse_version(&file.path, file.after.as_deref(), "changed", &mut findings);
        // If either side won't parse, that file is already blocked; comparing half of it
        // would only add noise like "every test was deleted".
        if let (Ok(old), Ok(new)) = (old, new) {
            before.extend(old);
            after.extend(new);
        }
    }
    let (before, after) = (tests_in(&before), tests_in(&after));
    findings.extend(rules::deleted_tests(&before, &after));
    findings.extend(rules::dropped_assertions(&before, &after));
    findings.extend(rules::added_skips(&before, &after));
    findings.extend(rules::test_main_never_runs(&before, &after));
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

/// The tests in one side's parsed files. Which funcs skip and which types are suites depends
/// on the whole package (every test file in the folder), so that is settled here.
fn tests_in(files: &[Parsed]) -> Vec<rules::Test> {
    let mut tests = Vec::new();
    for file in files {
        let package: Vec<&parse::GoFile> = files
            .iter()
            .filter(|f| rules::package(&f.path) == rules::package(&file.path))
            .map(|f| &f.file)
            .collect();
        let helpers = parse::skip_helpers(&package);
        let suites: Vec<&String> = package.iter().flat_map(|f| &f.suites).collect();
        for t in &file.file.tests {
            if t.suite.as_ref().is_some_and(|s| !suites.contains(&s)) {
                continue;
            }
            // Calls to funcs that skip, each marked whether it's behind a condition.
            let helper_skips: Vec<bool> = t
                .helper_calls
                .iter()
                .filter(|(callee, _)| helpers.contains(callee))
                .map(|(_, hard)| *hard)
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

/// The findings as plain text, one per line. Empty when there are none.
pub fn render(findings: &[Finding]) -> String {
    findings
        .iter()
        .map(|f| format!("{}: {}\n", f.path, f.message))
        .collect()
}
