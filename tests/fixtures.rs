//! The fixture harness: every folder in tests/fixtures/ is one case.
//! `before/` and `after/` are the repo on each side of a change; running the checks on all
//! of its files must print exactly `expected.txt` (empty when nothing is weakened).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use testguard::{ChangedFile, check, render};

/// Every file under `dir`, keyed by its path relative to `root` with `/` separators.
/// A missing `dir` is an empty side (git can't store an empty folder).
fn read_tree(root: &Path, dir: &Path, files: &mut BTreeMap<String, String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            read_tree(root, &path, files);
        } else {
            let rel = path.strip_prefix(root).unwrap();
            let rel: Vec<_> = rel.iter().map(|part| part.to_string_lossy()).collect();
            files.insert(rel.join("/"), fs::read_to_string(&path).unwrap());
        }
    }
}

fn run_case(case: &Path) -> String {
    let (mut before, mut after) = (BTreeMap::new(), BTreeMap::new());
    read_tree(&case.join("before"), &case.join("before"), &mut before);
    read_tree(&case.join("after"), &case.join("after"), &mut after);
    // Every file, changed or not: a fixture holds only what the case needs, which is what
    // `diff::changed_files` reads (the changed tests plus their packages, imports and go.mod).
    let paths: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    let changed: Vec<ChangedFile> = paths
        .into_iter()
        .map(|p| ChangedFile {
            path: p.clone(),
            before: before.get(p).cloned(),
            after: after.get(p).cloned(),
        })
        .collect();
    render(&check(&changed))
}

#[test]
fn every_fixture_prints_its_expected_output() {
    let mut cases: Vec<_> = fs::read_dir("tests/fixtures")
        .expect("tests/fixtures/ exists")
        .map(|e| e.unwrap().path())
        .collect();
    cases.sort();
    assert!(!cases.is_empty(), "no fixtures found");

    let mut failures = Vec::new();
    for case in &cases {
        let want = fs::read_to_string(case.join("expected.txt"))
            .unwrap_or_else(|_| panic!("{} has no expected.txt", case.display()))
            .replace("\r\n", "\n"); // a Windows checkout may add \r
        let got = run_case(case);
        if got != want {
            failures.push(format!(
                "{}\n--- want\n{want}--- got\n{got}",
                case.display()
            ));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn a_change_of_line_endings_alone_warns_about_nothing() {
    for case in ["python-expected-value-changed", "python-check-stricter"] {
        let path = format!("tests/fixtures/{case}/before/test_pay.py");
        let unix = fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        let changed = [ChangedFile {
            path: "test_pay.py".to_string(),
            after: Some(unix.replace('\n', "\r\n")),
            before: Some(unix),
        }];
        assert_eq!(render(&check(&changed)), "");
    }
}
