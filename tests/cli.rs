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

#[test]
fn check_blocks_a_deleted_test_and_passes_when_it_is_back() {
    let dir = std::env::temp_dir().join(format!("testguard-cli-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    fs::write(dir.join("pay_test.go"), BASE).unwrap();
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
