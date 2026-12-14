//! End to end: `testguard check` in a real git repo, the I/O edges fixtures don't reach.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const BASE: &str = "package pay\n\nimport \"testing\"\n\n\
func TestCharge(t *testing.T) { t.Fatal(\"a\") }\n\n\
func TestRefund(t *testing.T) { t.Fatal(\"b\") }\n";

fn run(dir: &Path, program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn git(dir: &Path, args: &[&str]) {
    let out = run(dir, "git", args);
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A fresh git repo in a temp folder named after `name`, with `files` committed on `main`.
fn repo(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("testguard-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    for (path, text) in files {
        fs::write(dir.join(path), text).unwrap();
    }
    git(&dir, &["add", "."]);
    git(
        &dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "base",
        ],
    );
    dir
}

#[test]
fn check_blocks_a_deleted_test_and_passes_when_it_is_back() {
    let dir = repo("cli", &[("pay_test.go", BASE)]);
    let testguard = env!("CARGO_BIN_EXE_testguard");

    let without_refund = BASE.split("\n\nfunc TestRefund").next().unwrap();
    fs::write(dir.join("pay_test.go"), without_refund).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("test `TestRefund` was deleted"));

    fs::write(dir.join("pay_test.go"), BASE).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // A base that doesn't exist is an error, and an error blocks.
    assert_eq!(
        run(&dir, testguard, &["check", "no-such-branch"])
            .status
            .code(),
        Some(2)
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_reads_helpers_from_unchanged_files_in_the_folder() {
    let helpers =
        "package pay\n\nimport \"testing\"\n\nfunc needsDB(t *testing.T) { t.Skip(\"no db\") }\n";
    let dir = repo("helpers", &[("pay_test.go", BASE), ("db_test.go", helpers)]);
    let testguard = env!("CARGO_BIN_EXE_testguard");

    let calls_helper = BASE.replace(
        "TestRefund(t *testing.T) {",
        "TestRefund(t *testing.T) { needsDB(t);",
    );
    fs::write(dir.join("pay_test.go"), calls_helper).unwrap();
    let out = run(&dir, testguard, &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("test `TestRefund` gained skips"));
    fs::remove_dir_all(&dir).unwrap();
}
