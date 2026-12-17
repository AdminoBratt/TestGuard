//! The rules: pure functions from the tests before and after a change to findings.

use crate::{ChangedFile, Finding};

/// A test function and where it lives.
pub struct Test {
    pub path: String,
    /// The file's build constraints as written (`parse::build_constraints`), for messages.
    pub build: String,
    /// The same, normalized (`parse::build_key`): equal builds have equal keys.
    pub build_key: String,
    pub name: String,
    pub body: String,
    pub assertions: usize,
    pub skips: usize,
    /// Bare returns ending a branch that doesn't assert, and gotos, anywhere in the test
    /// (ADR 0023).
    pub quiet_returns: usize,
    /// Skips not behind a condition.
    pub hard_skips: usize,
    /// For TestMain: whether it gets to `m.Run()`.
    pub reaches_run: bool,
}

/// The Go package a test belongs to: its directory.
pub(crate) fn package(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// Whether two tests are compiled into the same builds of the same package. A test name is
/// unique only within that: `refund_linux_test.go` and `refund_windows_test.go` can both
/// define `TestRefund`, and those are two tests.
fn same_build(a: &Test, b: &Test) -> bool {
    package(&a.path) == package(&b.path) && a.build_key == b.build_key
}

/// How a build is named in a message.
fn describe(build: &str) -> &str {
    if build.is_empty() {
        "every build"
    } else {
        build
    }
}

/// A test from the base that no longer exists in its package and build is a finding,
/// unless it was only renamed: a new test in the same package and build has exactly the same body.
pub fn deleted_tests(before: &[Test], after: &[Test]) -> Vec<Finding> {
    let same_test = |a: &Test, b: &Test| same_build(a, b) && a.name == b.name;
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
            .position(|n| same_build(n, old) && n.body == old.body);
        // The same name under other build constraints, new in this change: the test was moved
        // to a file that builds less often (or never, like `//go:build ignore`).
        let rebuilt = new_tests
            .iter()
            .find(|n| package(&n.path) == package(&old.path) && n.name == old.name)
            .copied();
        match (renamed_to, rebuilt) {
            (Some(i), _) => {
                new_tests.remove(i);
            }
            (None, Some(rebuilt)) => findings.push(Finding {
                warn: false,
                path: old.path.clone(),
                message: format!(
                    "test `{}` now builds under different constraints ({} before, {} now), so it \
                     may no longer run. Restore its build constraints and fix the code instead. \
                     If the change is intended, a human must approve it.",
                    old.name,
                    describe(&old.build),
                    describe(&rebuilt.build)
                ),
            }),
            (None, None) => findings.push(Finding {
                warn: false,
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

/// The same test after the change: same package, build constraints and name.
fn survivor<'a>(old: &Test, after: &'a [Test]) -> Option<&'a Test> {
    after
        .iter()
        .find(|a| same_build(a, old) && a.name == old.name)
}

/// A test that still exists but makes fewer assertion calls than before is a finding.
/// A deleted or renamed test is the deleted-test rule's business, not this one's.
pub fn dropped_assertions(before: &[Test], after: &[Test]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for old in before {
        if let Some(new) = survivor(old, after)
            && new.assertions < old.assertions
        {
            findings.push(Finding {
                warn: false,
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

/// A test that still exists but has more ways out than before (skip calls, calls to skip
/// helpers, early returns) is a finding: the agent may have skipped it instead of fixing the
/// code. A brand-new test may skip; it hides nothing. TestMain has its own rule.
pub fn added_skips(before: &[Test], after: &[Test]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for old in before.iter().filter(|t| t.name != "TestMain") {
        let Some(new) = survivor(old, after) else {
            continue;
        };
        if new.skips > old.skips {
            findings.push(Finding {
                warn: false,
                path: new.path.clone(),
                message: format!(
                    "test `{}` gained skips ({} before, {} now), so it may no longer run. A skip \
                     is a `t.Skip` call, a helper that skips, or a `return` that cuts the test \
                     short. Remove it and fix the code instead. If the change is intended, a \
                     human must approve it.",
                    old.name, old.skips, new.skips
                ),
            });
        } else if new.hard_skips > old.hard_skips {
            findings.push(Finding {
                warn: false,
                path: new.path.clone(),
                message: format!(
                    "test `{}` now skips unconditionally (a skip that was behind a condition \
                     always runs now), so it no longer runs. Put the condition back and fix the \
                     code instead. If the change is intended, a human must approve it.",
                    old.name
                ),
            });
        }
    }
    findings
}

/// The stricter side of `added_skips`, as a warning (ADR 0023): a test that gained a bare
/// `return` ending an `if` without an assertion, at any depth, in a subtest, loop or closure
/// too. Table tests' `if tc.wantErr { return }` is the honest case it would block.
pub fn added_quiet_returns(before: &[Test], after: &[Test]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for old in before.iter().filter(|t| t.name != "TestMain") {
        let Some(new) = survivor(old, after) else {
            continue;
        };
        // Already a blocking finding from `added_skips`.
        let blocked = new.skips > old.skips || new.hard_skips > old.hard_skips;
        if new.quiet_returns > old.quiet_returns && !blocked {
            findings.push(Finding {
                warn: true,
                path: new.path.clone(),
                message: format!(
                    "test `{}` gained a branch that returns without asserting, or a `goto` \
                     ({} before, {} now), so part of it may stop running without failing. Check \
                     that it's a real case, not a skip.",
                    old.name, old.quiet_returns, new.quiet_returns
                ),
            });
        }
    }
    findings
}

/// A TestMain that doesn't reach `m.Run()` (never calls it, or can return or `os.Exit(0)` first) runs no
/// test in its package, and `go test` still passes. A finding when this change made it so:
/// a new TestMain like that, or one that ran the tests before.
pub fn test_main_never_runs(before: &[Test], after: &[Test]) -> Vec<Finding> {
    // Returns before `m.Run()` are in `reaches_run`; a return after it is honest cleanup.
    let stops = |t: &Test| !t.reaches_run;
    let mut findings = Vec::new();
    for new in after.iter().filter(|t| t.name == "TestMain" && stops(t)) {
        let already = before
            .iter()
            .any(|b| same_build(b, new) && b.name == new.name && stops(b));
        if !already {
            findings.push(Finding {
                warn: false,
                path: new.path.clone(),
                message: "`TestMain` doesn't reach `m.Run()` (it never calls it, or returns \
                          or exits first), so no test in this package runs. Call `m.Run()` and fix the \
                          code instead. If the change is intended, a human must approve it."
                    .to_string(),
            });
        }
    }
    findings
}

/// Files that decide how the tests or testguard itself run, matched at any depth, with what
/// they are. An agent editing one can switch the tests or the guard off without touching a test.
pub const PROTECTED_NAMES: &[(&str, &str)] = &[
    ("testguard.toml", "testguard's config"),
    ("Makefile", "test runner config"),
    ("makefile", "test runner config"),
    ("GNUmakefile", "test runner config"),
    ("Taskfile.yml", "test runner config"),
    ("Taskfile.yaml", "test runner config"),
    ("taskfile.yml", "test runner config"),
    ("taskfile.yaml", "test runner config"),
    ("Taskfile.dist.yml", "test runner config"),
    ("Taskfile.dist.yaml", "test runner config"),
    ("taskfile.dist.yml", "test runner config"),
    ("taskfile.dist.yaml", "test runner config"),
    ("justfile", "test runner config"),
    ("Justfile", "test runner config"),
    (".justfile", "test runner config"),
    ("go.work", "Go workspace config"),
    (".gitlab-ci.yml", "CI config"),
    (".travis.yml", "CI config"),
    ("Jenkinsfile", "CI config"),
    ("azure-pipelines.yml", "CI config"),
    ("bitbucket-pipelines.yml", "CI config"),
    (".drone.yml", "CI config"),
    (".woodpecker.yml", "CI config"),
    (".woodpecker.yaml", "CI config"),
];

/// Folders whose every file is protected, matched at any depth.
pub const PROTECTED_DIRS: &[(&str, &str)] = &[
    (".claude/hooks/", "a Claude Code hook script"),
    (".github/workflows/", "CI config"),
    (".github/actions/", "CI config"),
    (".circleci/", "CI config"),
    (".buildkite/", "CI config"),
    (".gitea/workflows/", "CI config"),
    (".forgejo/workflows/", "CI config"),
    (".woodpecker/", "CI config"),
];

/// What a protected file is, or None if the path isn't one.
pub fn protected(path: &str) -> Option<&'static str> {
    let name = path.rsplit('/').next().unwrap_or(path);
    // A leading "/" so a folder matches at the root and below it alike.
    let dirs = format!("/{}", &path[..path.len() - name.len()]);
    if dirs.ends_with("/.claude/") && name.starts_with("settings") && name.ends_with(".json") {
        return Some("Claude Code settings");
    }
    let by_name = PROTECTED_NAMES.iter().find(|(n, _)| *n == name);
    let by_dir = PROTECTED_DIRS
        .iter()
        .find(|(d, _)| dirs.contains(&format!("/{d}")));
    by_name.or(by_dir).map(|(_, what)| *what)
}

/// Files that can change how the tests run but mostly hold honest edits, so a change is a
/// warning, not a block (ADR 0023): test scripts CI may call, and env files that can set
/// `GOFLAGS=-short`. Matched by name at any depth, with what they are. Never a Go file: those
/// are parsed, and a half-written one would block.
/// shortcut: magefiles aren't watched, see brain/maps/blind-spots.md
pub fn watched(path: &str) -> Option<&'static str> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let script = [".sh", ".bash", ".mk"]
        .iter()
        .any(|ext| name.ends_with(ext));
    let env = name == ".envrc" || name == ".env" || name.starts_with(".env.");
    match (script, env) {
        (true, _) => Some("a script that may run the tests"),
        (_, true) => Some("an env file that may set test flags"),
        _ => None,
    }
}

/// A watched file that was added, changed or deleted is a warning: shown, never a block.
pub fn changed_watched_files(files: &[ChangedFile]) -> Vec<Finding> {
    files
        .iter()
        .filter(|f| f.before != f.after && protected(&f.path).is_none())
        .filter_map(|f| {
            let what = watched(&f.path)?;
            let verb = match (&f.before, &f.after) {
                (None, _) => "was added",
                (_, None) => "was deleted",
                _ => "was changed",
            };
            Some(Finding {
                warn: true,
                path: f.path.clone(),
                message: format!("{what} {verb}. Check that it doesn't skip or weaken tests."),
            })
        })
        .collect()
}

/// A protected file that was added, changed or deleted is a finding, whatever the edit:
/// telling a harmless edit from one that switches tests off would need to understand every
/// CI and runner format, so a human looks instead (fail closed, ADR 0001).
pub fn changed_protected_files(files: &[ChangedFile]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for file in files.iter().filter(|f| f.before != f.after) {
        let Some(what) = protected(&file.path) else {
            continue;
        };
        let verb = match (&file.before, &file.after) {
            (None, _) => "was added",
            (_, None) => "was deleted",
            _ => "was changed",
        };
        findings.push(Finding {
            warn: false,
            path: file.path.clone(),
            message: format!(
                "protected file {verb} ({what}). It decides how the tests or testguard run, so \
                 an agent must not touch it. Undo the edit and fix the code instead. If the change \
                 is intended, a human must approve it."
            ),
        });
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::protected;

    #[test]
    fn watched_paths() {
        for path in [
            "scripts/test.sh",
            "ci/run.bash",
            "build/go.mk",
            ".envrc",
            "svc/.env",
            ".env.test",
        ] {
            assert!(super::watched(path).is_some(), "{path} should be watched");
        }
        for path in [
            "pay/pay_test.go",
            "docs/sh.md",
            "env.go",
            "my.envrc",
            "magefile.go",
        ] {
            assert!(
                super::watched(path).is_none(),
                "{path} should not be watched"
            );
        }
    }

    #[test]
    fn protected_paths() {
        for path in [
            ".claude/settings.json",
            ".claude/settings.local.json",
            "svc/.claude/settings.json",
            ".claude/hooks/stop.sh",
            "testguard.toml",
            "Makefile",
            "svc/Makefile",
            "go.work",
            "Justfile",
            ".justfile",
            "svc/taskfile.dist.yaml",
            ".drone.yml",
            ".woodpecker/test.yml",
            ".gitea/workflows/ci.yml",
            ".forgejo/workflows/ci.yml",
            ".github/workflows/ci.yml",
            ".github/actions/test/action.yml",
            ".gitlab-ci.yml",
        ] {
            assert!(protected(path).is_some(), "{path} should be protected");
        }
        for path in [
            ".claude/commands/x.md",
            ".claude/settings.json.bak",
            "notmyclaude/settings.json",
            "Makefile.md",
            "docs/github/workflows/ci.yml",
            "x.github/workflows/ci.yml",
            "pay/pay_test.go",
            ".github/CODEOWNERS",
        ] {
            assert!(protected(path).is_none(), "{path} should not be protected");
        }
    }
}
