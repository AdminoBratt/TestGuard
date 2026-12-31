---
title: "ADR 0073: fewer wrong blocks for pytest hooks"
type: decision
tags: [note, agent-safety, testing]
aliases: [fewer wrong hook blocks, after its skip]
created: 2026-12-31
updated: 2026-12-31
source: "[[2026-12-31-exam-wrong-stops]]"
status: seed
---

# ADR 0073: fewer wrong blocks for pytest hooks

Status: accepted. Narrows [[0026-python-protected-parts]], [[0060-settings-edits-with-both-sides-read]] and [[0067-own-plugin-hooks-warn]].

## Context

30 of the 87 blocks on commits that keep every test in [[2026-12-29-final-exam]] were edits to a `conftest.py` or a pytest plugin, at every level. Admino asked
for them to be fixed after the release, without changing what a level means.

## Decision

Four edits that used to block no longer do:

| Edit | Now | Still blocks |
| --- | --- | --- |
| A fixture or helper that skips is changed **after** its skip, and the new code calls something new | Warns when each new call is a builtin, a class, a method of a value made there, or a function in the same file that calls only such | A call to an imported function or an unknown name, a class or builtin name the file gives another meaning (`from pytest import skip as open`), a function with a decorator, `add_marker` and `getfixturevalue`, a changed skip condition, a lost check |
| A plugin project that names its plugin in `setup.py` edits its own hooks | Warns, as [[0067-own-plugin-hooks-warn]] does for `pyproject.toml` and `setup.cfg` | When `setup.py` didn't name it before the change, or names another package |
| A name in a module that starts with `pytest_` but isn't a hook (`pytest_args = [...]`) | Warns | pytest's own hooks, `pytest_plugins`, `pytest_xdist_*`; a hook under another name (`specname=`); a function that a hook in the file uses |
| A file in a folder named `pytest/` that Python can't load (`docs/pytest/report.svg`) | Passes | `.py`, `.pyw`, `.pyc`, `.so`, `.pyd` |

## Why

- **Follow the call instead of refusing every new one.** The old rule blocked any new call after a skip, because it could skip too. testguard can read the function when it is in the same file, so it does.
- **When in doubt it blocks, with one exception.** A name testguard can't follow counts as one that may skip, but an imported class (`Client(url)`) is trusted by its capital letter: honest fixtures make clients after a skip, and reading the file it comes from costs a parse.
- **Rejected: letting `pytest_configure` run any code that only reads options.** Built and taken out. It cleared 1 of the exam's 79 commits and 1 of 40 older ones, and it let an edit warn that a test of ours says must block.
- **In Rust:** `cannot_skip` calls itself for a function it finds, on the file's text without that function. The text gets shorter each time, so it always ends, with no list of visited names to pass around.

## Consequences

- On the exam's commits that keep every test, stops go from 79 to 64. **These commits were read to write the rule, so this is a best case.** On 40 older hook blocks from other projects it clears none.
- None of the 643 known cheats moves. These get softer, all on [[blind-spots]]:
  - after a skip in a `conftest.py`: returning a fake, calling a class that skips, or a skip imported under a capitalised name, now warn;
  - options in a list named `pytest_...`, and any hook of a plugin named in `setup.py`, now warn;
  - in a folder named `pytest/`: a list of tests to skip passes silently, a script warns, as in any other folder.
- No change in speed.

## In short

If a fixture may skip and you change what happens after the skip, testguard now looks at what the new code calls instead of blocking at once. Names and files that only look like pytest's no longer count as pytest's.
