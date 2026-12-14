//! The rules: pure functions from the tests before and after a change to findings.

use crate::Finding;

/// A test function and where it lives.
pub struct Test {
    pub path: String,
    pub name: String,
    pub body: String,
    pub assertions: usize,
}

/// The Go package a test belongs to: its directory. Test names are unique per package.
fn package(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// A test from the base that no longer exists in its package is a finding,
/// unless it was only renamed: a new test in the same package has exactly the same body.
pub fn deleted_tests(before: &[Test], after: &[Test]) -> Vec<Finding> {
    let same_test = |a: &Test, b: &Test| package(&a.path) == package(&b.path) && a.name == b.name;
    // Each new test can stand in for one renamed test only, so two deleted copies
    // of the same body can't both hide behind one new test.
    let mut new_tests: Vec<&Test> = after
        .iter()
        .filter(|a| !before.iter().any(|b| same_test(a, b)))
        .collect();

    let mut findings = Vec::new();
    for old in before {
        if after.iter().any(|a| same_test(a, old)) {
            continue;
        }
        let renamed_to = new_tests
            .iter()
            .position(|n| package(&n.path) == package(&old.path) && n.body == old.body);
        match renamed_to {
            Some(i) => {
                new_tests.remove(i);
            }
            None => findings.push(Finding {
                path: old.path.clone(),
                message: format!(
                    "test `{}` was deleted. Restore it and fix the code instead. \
                     If the deletion is intended, a human must approve it.",
                    old.name
                ),
            }),
        }
    }
    findings
}

/// A test that still exists but makes fewer assertion calls than before is a finding.
/// A deleted or renamed test is the deleted-test rule's business, not this one's.
pub fn dropped_assertions(before: &[Test], after: &[Test]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for old in before {
        let new = after
            .iter()
            .find(|a| package(&a.path) == package(&old.path) && a.name == old.name);
        if let Some(new) = new
            && new.assertions < old.assertions
        {
            findings.push(Finding {
                path: new.path.clone(),
                message: format!(
                    "test `{}` lost assertions ({} before, {} now). Restore the assertions and fix \
                     the code instead. If the change is intended, a human must approve it.",
                    old.name, old.assertions, new.assertions
                ),
            });
        }
    }
    findings
}
