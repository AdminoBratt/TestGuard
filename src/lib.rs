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
pub fn check(files: &[ChangedFile]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut before = Vec::new();
    let mut after = Vec::new();
    for file in files.iter().filter(|f| is_test_file(&f.path)) {
        let old = parse_version(&file.path, file.before.as_deref(), "base", &mut findings);
        let new = parse_version(&file.path, file.after.as_deref(), "changed", &mut findings);
        // If either side won't parse, that file is already blocked; comparing half of it
        // would only add noise like "every test was deleted".
        if let (Some(old), Some(new)) = (old, new) {
            before.extend(old);
            after.extend(new);
        }
    }
    findings.extend(rules::deleted_tests(&before, &after));
    findings.extend(rules::dropped_assertions(&before, &after));
    findings.extend(rules::added_skips(&before, &after));
    findings.extend(rules::test_main_never_runs(&before, &after));
    findings
}

/// The tests in one version of a file (none if the file doesn't exist on that side),
/// or `None` plus a blocking finding if it won't parse.
fn parse_version(
    path: &str,
    source: Option<&str>,
    version: &str,
    findings: &mut Vec<Finding>,
) -> Option<Vec<rules::Test>> {
    let Some(source) = source else {
        return Some(Vec::new());
    };
    let build = parse::build_constraints(path, source);
    match parse::go_tests(source) {
        Ok(found) => Some(
            found
                .into_iter()
                .map(|t| rules::Test {
                    path: path.to_string(),
                    build: build.clone(),
                    name: t.name,
                    body: t.body,
                    assertions: t.assertions,
                    skips: t.skips,
                    runs: t.runs,
                })
                .collect(),
        ),
        Err(e) => {
            findings.push(Finding {
                path: path.to_string(),
                message: format!(
                    "the {version} version can't be parsed ({e}), so testguard can't tell \
                     which tests changed and blocks. Fix the syntax so the file parses."
                ),
            });
            None
        }
    }
}

/// The findings as plain text, one per line. Empty when there are none.
pub fn render(findings: &[Finding]) -> String {
    findings
        .iter()
        .map(|f| format!("{}: {}\n", f.path, f.message))
        .collect()
}
