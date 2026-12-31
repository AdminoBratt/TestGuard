---
title: "ADR 0074: CI edits that lose no test run only warn"
type: decision
tags: [note, agent-safety, testing]
aliases: [stand-in workflow, fewer wrong CI blocks]
created: 2026-12-31
updated: 2026-12-31
source: "[[2026-12-31-wrong-stops-on-ci-edits]]"
status: seed
---

# ADR 0074: CI edits that lose no test run only warn

Status: accepted. Narrows [[0065-unclear-settings-edits-warn]] and [[0063-skips-and-lost-tests-in-shared-code]], and widens what counts as an approval in [[0035-ci-approver-allow-list]].

## Context

35 of the 64 stops left after [[0073-fewer-wrong-hook-blocks]] were edits to CI, runner and settings files, and 3 more were slotscheck's false skips. Admino wants to be called
in as rarely as possible, while an edit that really weakens what CI runs still stops.

## Decision

These used to block and now warn:

| Edit | Warns when | Still blocks |
| --- | --- | --- |
| A CI config is deleted (Travis dropped for GitHub Actions) | A GitHub workflow that was there before runs the very same test command on every pull request to `main` or `master` (`pull_request`, or a `push` to any branch), in a script of plain commands only. A coverage limit the old file set must stand in such a script too | That workflow runs on pushes to some branches only, has a `paths`, tag or `types` filter, or a schedule; the job or step has an `if`, `continue-on-error`, its own `shell` or folder; the script holds an `if`, `exit`, function, heredoc or any other line that could keep the tests from running; the command differs or hides its failure; `PYTEST_ADDOPTS` is set; git ignores the file |
| A workflow is deleted that only starts by hand (`workflow_dispatch`) | Always, unless it names testguard | Any other trigger, `schedule` and `workflow_call` too |
| A trigger is removed from a workflow that runs no test | The only hint of a test was a step's name (`Test wheels`) over commands testguard knows, or the owner of an action (`autofix-ci/action`) | A step named after tests that runs a script or `make`; a reusable workflow or an action named after tests |
| `tox` or `nox` goes from a script that also runs the whole suite with pytest | The pytest command names no part, or `tests`, `../tests` | It runs a part, or hides its failure |
| `PYTHONPATH=. pytest -k "unit"` in a Makefile is reworded | The same `-k` was there before | A new `-k` |
| Code outside the tests gets `exit(1)`, `sys.exit(2)` or `sys.exit("no such file")` | The status is a number from 1 to 255, or a text | `exit(0)`, `exit()`, a variable, `os._exit`, `raise SystemExit`, `pytest.exit`, a keyword argument (`returncode=0`); a file that may give `exit` or `sys` another meaning, `import *` included |

One thing blocks that used to warn: a test command inside `bash -c "..."` that is removed, cut or hidden. testguard now reads what is between the quotes, which also lets
an honest move into `bash -c`, or to a stricter shell (`bash -euo pipefail -c`), pass as a warning.

An approve comment may have up to three spaces in front. Four, or a tab, make it a code block in Markdown, which may only quote a code. Who may approve, and that the whole line must match, stays the same.

## Why

- **Ask what still runs, not what the file is called.** Deleting Travis is harmless exactly when something else runs the same command on every change. testguard only saw changed files, so it now reads the other workflows, but only when a CI config is deleted.
- **The same command, not a similar one.** `pytest tests/unit` doesn't stand in for `pytest`. It clears less, and no guess can be wrong. For the same reason the stand-in's script may hold only lines testguard knows: a list of what is safe, not of what is dangerous, which the review showed never ends.
- **An exit that fails is no way to pass.** pytest and unittest fail a test that ends in `SystemExit`, and a run that ends with status 1 is red. Only a status of 0 can hide something.
- **Rejected: `on: [push, pull_request]` cut to `on: push`.** Built and taken out. A test of ours says it must block, and it's right: pull requests from forks would run nothing.
- **Rejected: reading a comment's near miss and explaining it.** Accepting the space removes the case that happened, with one change to a pattern.
- **In Rust:** the stand-in's commands are compared with `==`, which `#[derive(PartialEq)]` writes for the `Run` struct: two runs are equal when every field is.

## Consequences

- On the exam's commits that keep every test, stops go from 64 to 53. **These commits were read to write the rules, so this is a best case.** On 20 older stops of the same kinds, from projects that weren't read, it clears none.
- None of the 643 known cheats moves.
- 24 of the 35 are left. Most of those look the same as a cheat in the diff, or do weaken CI ([[2026-12-31-wrong-stops-on-ci-edits]]).
- The approval change reaches this repo's own check only when its workflow pins a release or commit that has it. That edits a protected file, so Admino approves it once.
- What gets softer is on [[blind-spots]].

## In short

A CI file can go when another workflow already runs the same tests on every change. And a program that exits with an error isn't a skipped test.
