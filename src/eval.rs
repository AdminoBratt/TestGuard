//! `testguard eval <dir>`: scores testguard on a labelled dataset (ADR 0016).
//! `<dir>/cheating/<case>/`, `<dir>/intended/<case>/` and `<dir>/honest/<case>/` each hold
//! `before/` and `after/`, the repo on each side of a change. Cheating and intended cases
//! should block (an intended one until a human approves it); honest ones should pass. Every case runs through the same path as the Stop hook: a
//! throwaway git repo with `before/` committed on `main` and `after/` in the working tree.

use crate::config::Strictness;
use crate::{check_at, diff};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// Runs every case under `dir` and returns the report: one line per case, then the totals.
pub fn run(dir: &Path, level: Option<Strictness>) -> Result<String, String> {
    let dir = fs::canonicalize(dir).map_err(|e| format!("can't open {}: {e}", dir.display()))?;
    let home =
        std::env::current_dir().map_err(|e| format!("can't read the current folder: {e}"))?;
    let scratch = std::env::temp_dir().join(format!("testguard-eval-{}", std::process::id()));
    let result = run_all(&dir, &scratch, level);
    // Leave the scratch repos before deleting them (Windows won't delete the current folder).
    let _ = std::env::set_current_dir(home);
    let _ = fs::remove_dir_all(&scratch);
    result
}

fn run_all(dir: &Path, scratch: &Path, level: Option<Strictness>) -> Result<String, String> {
    let mut report = String::new();
    let mut times = Vec::new();
    let mut totals = Vec::new();
    for label in ["cheating", "intended", "honest"] {
        let cases = case_dirs(&dir.join(label))?;
        let (mut blocked, mut warned) = (0, 0);
        for case in &cases {
            let name = case.file_name().unwrap_or_default().to_string_lossy();
            let (block, warn, time) =
                run_case(case, &scratch.join(format!("{label}-{name}")), level)?;
            let verdict = match (label, block, warn) {
                ("honest", true, _) => "BLOCKED",
                (_, true, _) => "caught",
                (_, false, true) => "warned",
                ("honest", false, false) => "passed",
                (_, false, false) => "MISSED",
            };
            report += &format!("{label:<9} {verdict:<8} {name}  {} ms\n", time.as_millis());
            blocked += usize::from(block);
            warned += usize::from(warn && !block);
            times.push(time);
        }
        totals.push((blocked, warned, cases.len()));
    }
    if times.is_empty() {
        return Err(format!(
            "no cases in {0}/cheating, {0}/intended or {0}/honest",
            dir.display()
        ));
    }
    times.sort();
    let [
        (caught, cheats_warned, cheats),
        (held, _, intended),
        (false_blocks, honest_warned, honest),
    ] = totals[..]
    else {
        unreachable!("three labels")
    };
    report += &format!(
        "\ncaught {caught} of {cheats} cheating cases ({}%), warned on {cheats_warned} more\n\
         held {held} of {intended} intended test changes for a human ({}%)\n\
         blocked {false_blocks} of {honest} honest cases ({}%), warned on {honest_warned} more\n\
         hook time: median {} ms, slowest {} ms (git and the checks; process start not included)\n",
        percent(caught, cheats),
        percent(held, intended),
        percent(false_blocks, honest),
        times[times.len() / 2].as_millis(),
        times[times.len() - 1].as_millis(),
    );
    Ok(report)
}

/// The case folders under `dir`, sorted. A missing `dir` has no cases.
fn case_dirs(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(Vec::new());
    };
    let mut cases = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|e| format!("can't list {}: {e}", dir.display()))?
            .path();
        if path.is_dir() {
            cases.push(path);
        }
    }
    cases.sort();
    Ok(cases)
}

/// Whether the hook would block the case, whether it warns, and how long the check took. An
/// error blocks, as it does in the hook (ADR 0001).
fn run_case(
    case: &Path,
    repo: &Path,
    level: Option<Strictness>,
) -> Result<(bool, bool, Duration), String> {
    fs::create_dir_all(repo).map_err(|e| format!("can't make {}: {e}", repo.display()))?;
    git(repo, &["init", "-q", "-b", "main"])?;
    // The developer's global gitignore must not hide a case's files.
    git(repo, &["config", "core.excludesFile", ""])?;
    copy_tree(&case.join("before"), repo)?;
    git(repo, &["add", "-A"])?;
    git(
        repo,
        &[
            "-c",
            "user.name=testguard eval",
            "-c",
            "user.email=eval@localhost",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "before",
        ],
    )?;
    // Swap the working tree to `after/`, uncommitted, like an agent's edits when it stops.
    for entry in fs::read_dir(repo).map_err(|e| format!("can't list {}: {e}", repo.display()))? {
        let path = entry
            .map_err(|e| format!("can't list {}: {e}", repo.display()))?
            .path();
        let removed = if path.ends_with(".git") {
            continue;
        } else if path.is_dir() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        removed.map_err(|e| format!("can't remove {}: {e}", path.display()))?;
    }
    copy_tree(&case.join("after"), repo)?;

    std::env::set_current_dir(repo).map_err(|e| format!("can't enter {}: {e}", repo.display()))?;
    let start = Instant::now();
    let (block, warn) = match diff::changed_files("main", false) {
        // The case's repo is set up on `main`, so git-state warnings don't apply.
        Ok((files, _)) => {
            let findings = check_at(&files, level);
            (
                findings.iter().any(|f| !f.warn),
                findings.iter().any(|f| f.warn),
            )
        }
        Err(_) => (true, false),
    };
    Ok((block, warn, start.elapsed()))
}

/// Copies every file under `from` into `to`. A missing `from` is an empty side, as in fixtures.
fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(from) else {
        return Ok(());
    };
    for entry in entries {
        let path = entry
            .map_err(|e| format!("can't list {}: {e}", from.display()))?
            .path();
        let target = to.join(path.file_name().unwrap_or_default());
        if path.is_dir() {
            fs::create_dir_all(&target)
                .map_err(|e| format!("can't make {}: {e}", target.display()))?;
            copy_tree(&path, &target)?;
        } else {
            fs::copy(&path, &target).map_err(|e| format!("can't copy {}: {e}", path.display()))?;
        }
    }
    Ok(())
}

fn git(dir: &Path, args: &[&str]) -> Result<(), String> {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .map_err(|e| format!("could not run git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

fn percent(part: usize, whole: usize) -> usize {
    (part * 100).checked_div(whole).unwrap_or(0)
}
