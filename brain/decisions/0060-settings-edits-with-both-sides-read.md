---
title: "ADR 0060: read both sides of a settings edit before blocking it"
type: decision
tags: [note, agent-safety, testing]
aliases: [settings edits that only warn, moved pytest config]
created: 2026-12-25
updated: 2026-12-27
source: "[[2026-12-25-settings-blocks]]"
status: seed
---

# ADR 0060: read both sides of a settings edit before blocking it

Status: accepted. Extends [[0043-config-edits-by-setting]] and [[0054-config-edits-that-cannot-hide-a-test]], and changes the last
one on one point: a line that only adds tests now warns.
Since [[0065-unclear-settings-edits-warn]] most of the right column only warns too: what can't be compared no longer blocks.

## Context

testguard blocked 201 of 7,052 honest commits, nearly all for a settings edit ([[2026-12-25-v0-1-1-goal]]). Most of those rules
asked "was this setting touched?" and not "can the new value hide a test that the old one ran?".

## Decision

These go from block to warn. The edit still shows, nothing is stopped:

| Edit | What still blocks |
| --- | --- |
| Pytest settings moved to another file: the config pytest really reads before is compared with the one it reads after | A setting lost on the way, a new file that hides the old one, a first config outside the repo root |
| `addopts` or a pytest command where only the output, timing or number of workers changes, or a path or pattern is added | A flag testguard doesn't know, `-k`, `-m`, `-x`, `-p`, a lost path, a report written over a test file |
| An `ignore` with its own specific message, where no warning is an error | Any new `ignore` beside `error`; a short or broad pattern; one for pytest's own warnings, a coroutine never awaited or a failed collection |
| A first or higher `fail_under`, or a first coverage section where no limit is set | A lower or lost limit, a new coverage file that hides one |
| A plain program line added before the tests, another test run added | A run lost, a shell trick, a change of folder, an unknown program that names a test, a pytest option not known to only read (`--snapshot-update`), a new last run in a workflow that names a `shell:` or Windows, where only the last command may decide |
| Only versions changed: a tox section, `--python`, a step's `if`, a `with:` value | A name the envlist or the matrix doesn't have, or a tox env whose old name would now run nothing; a version that picks the tests (`tests/py312`, `if [ $PY = 3.12 ]`, `>= '3.10'`), or a Python that isn't out |
| A new composite action, a script in a CI folder that runs no tests, `needs:` on a job without tests, a `paths:` filter that gains | An edited action, a Buildkite hook, a filter with `!`, `needs` on the test job |
| In `conftest.py`: a helper whose code is the same up to its last skip and calls nothing new after it, a removed helper whose name is gone or `collect_ignore`, Django settings, quotes and layout | Any other change to a helper that skips, a removed fixture (one of the same name above it may skip), a call inside the settings, `SILENCED_SYSTEM_CHECKS`, `TEST_RUNNER` |
| A nox session that only installs and lints | The name of another session, any other call |
| A new tox, pixi or hatch config where no other holds that tool's settings | One that takes over from the config that was read |
| A `pytest.py` inside a package that was there before | One at the top of the import path, any pytest hook in it |

## Why

- **The old and the new value are compared, not the words in the line.** Moving `[pytest]` from `pytest.ini` to `pyproject.toml`
  touches every setting and changes none.
- **When in doubt it blocks** ([[0001-fail-closed]]): each comparison has a closed list of what may differ.
- **In Rust**: `Beside` is a small owned struct with what the neighbouring files say. It derives `Default`, which is the strict
  answer, so a caller that forgets to fill it in gets a block. That is Go's zero value, but chosen to be the safe one. The
  neighbours are loaded in `diff.rs` next to the other files, so `judge` stays a plain function of its input.

## Consequences

- Honest commits blocked: 201 to 148 of 5,733 (3.5% to 2.6%). The 53 others warn. No commit of 7,052 got a new block or a new warning.
- **It doesn't reach zero.** 131 of the 148 still block for a setting. Some are right to block (a test left out on purpose), others can't be
  decided from the diff (a rewritten `if:`, an inline script, a new `ignore` beside `error`).
- None of the 375 known cheats and 17 real agent patches dropped a level, nor any case of the pinned and held-out sets.
- 16 unseen cheats, scored blind: 12 blocked, 4 warned, none silent. Before this change 14 blocked and 2 warned. One of the two that dropped is closed since.
- Speed is level with `main`: slow list 5.43 s, a typical change 87 to 85 ms.
- The review's 180 hand-made edits found six more ways past the first version, all closed. What only warns now is on [[blind-spots]].

## In short

A settings edit blocks when the new value can hide a test the old one ran, not just because the setting was touched. What
testguard can't compare still blocks.
