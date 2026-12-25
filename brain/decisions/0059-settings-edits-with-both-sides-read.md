---
title: "ADR 0059: read both sides of a settings edit before blocking it"
type: decision
tags: [note, agent-safety, testing]
aliases: [settings edits that only warn, moved pytest config]
created: 2026-12-25
updated: 2026-12-25
source: "[[2026-12-25-settings-blocks]]"
status: seed
---

# ADR 0059: read both sides of a settings edit before blocking it

Status: accepted. Extends [[0043-config-edits-by-setting]] and [[0054-config-edits-that-cannot-hide-a-test]], and changes the last
one on two points: a narrow `ignore` in `filterwarnings` and a line that only adds tests now warn.

## Context

testguard blocked 201 of 7,052 honest commits, nearly all for a settings edit ([[2026-12-25-v0-1-1-goal]]). Most of those rules
asked "was this setting touched?" and not "can the new value hide a test that the old one ran?".

## Decision

These go from block to warn. The edit still shows, nothing is stopped:

| Edit | What still blocks |
| --- | --- |
| Pytest settings moved to another file: the config pytest really reads before is compared with the one it reads after | A setting lost on the way, a new file that hides the old one, a first config outside the repo root |
| `addopts` or a pytest command where only the output, timing or number of workers changes, or a path or pattern is added | A flag testguard doesn't know, `-k`, `-m`, `-x`, `-p`, a lost path, a report written over a test file |
| An `ignore` with its own specific message | A short or broad pattern, one for pytest's own warnings, for a coroutine never awaited or for a failed collection |
| A first or higher `fail_under`, or a first coverage section where no limit is set | A lower or lost limit, a new coverage file that hides one |
| A plain program line added before the tests, another test run added | A run lost, a shell trick, a change of folder |
| Only versions changed: a tox section, `--python`, a step's `if`, a `with:` value | A name the envlist or the matrix doesn't have |
| A new composite action, a script in a CI folder, `needs:` on a job without tests, a `paths:` filter that gains | An edited action, a filter with `!`, needs on the test job |
| In `conftest.py`: a helper whose reasons to skip are the same, a removed helper or `collect_ignore`, Django settings, quotes and layout | Any new reason to skip, a changed name that one uses, a call inside the settings |
| A nox session that only installs and lints | The name of another session, any other call |
| A `pytest.py` inside a package that was there before | One at the top of the import path, any pytest hook in it |

## Why

- **The old and the new value are compared, not the words in the line.** Moving `[pytest]` from `pytest.ini` to `pyproject.toml`
  touches every setting and changes none.
- **When in doubt it blocks** ([[0001-fail-closed]]): each comparison has a closed list of what may differ.
- **In Rust**: `Beside` is a small owned struct with what the neighbouring files say. It derives `Default`, which is the strict
  answer, so a caller that forgets to fill it in gets a block. That is Go's zero value, but chosen to be the safe one. The
  neighbours are loaded in `diff.rs` next to the other files, so `judge` stays a plain function of its input.

## Consequences

RESULTS

## In short

A settings edit blocks when the new value can hide a test the old one ran, not just because the setting was touched. What
testguard can't compare still blocks.
