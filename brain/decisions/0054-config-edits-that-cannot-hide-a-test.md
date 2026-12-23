---
title: "ADR 0054: config edits that can't switch a test off only warn"
type: decision
tags: [note, agent-safety, testing]
aliases: [harmless config edits, block to warn for config]
created: 2026-12-23
updated: 2026-12-23
source: "[[2026-12-23-harmless-config-edits]]"
status: seed
---

# ADR 0054: config edits that can't switch a test off only warn

Status: accepted. Extends [[0043-config-edits-by-setting]] and [[0046-read-makefile-nox-travis]].

## Context

In loop round 2, 72 of 1,930 honest commits blocked, and many of those were config edits that can't hide a
failing test: a new release workflow, a version number in a lint job, a fixed typo in a `conftest.py`
comment ([[2026-12-23-loop-round-2-holes]]). The ranking proposed a few narrow rules, but nobody had tried to
cheat past them yet.

## Decision

These go from block to warn (the edit still shows, nothing is stopped):

| Edit | What still blocks |
| --- | --- |
| A new workflow file, or a new job in an old one | It mentions testguard, has `continue-on-error`, puts a `\|\|` on a test command, is in a workflow that others call (`workflow_call`), or deletes tests and also pushes, commits or calls the GitHub API |
| A script that names no test, with `\|\| true` in it | Anything that deletes or rewrites tests |
| A lint-only tox section renamed by Python version, `skip_install` on an env that runs no tests | The same on an env that runs tests, or whose commands stand elsewhere (`{[base]cmds}`); a name part that isn't a Python version (`ci-`) |
| A matrix `exclude` for a value that is new in the same edit | An exclude of anything that ran before, one with an expression, or a coded number (`0x1`) |
| `filterwarnings` made stricter: an `ignore` removed or an `error` added | A new `ignore`, a new order (the last match wins), or an `error::module.Name` from outside pytest: pytest imports that module, which can change the run |
| Other package names in a nox `session.install(...)` | The project itself (`"."`) gone, so that a published version is tested; options, paths, archives, URLs, f-strings and any other code |
| A pytest hook in `conftest.py` whose code is the same without comments, docstrings, type hints and skip reasons | Any other change to it |

`>=8.1,<9` in a command is a version limit, no longer read as a shell redirect.

**Two holes the attacks found are closed**, so these newly block:

- A line added after `pytest && x` at the end of a script. The shell stops at the first failure (`bash -e`), but
  not inside a `&&` chain, so the new line decided the result.
- A Python file with an odd encoding (`# coding: utf-7`) or a bare carriage return. Python then reads
  code where testguard reads a comment. Encodings that read ASCII as ASCII (Latin-1, `cp1251`, `gbk` and
  the like) still work.

## Why

- **Two ideas from the ranking were dropped after an attack beat them.** "Only new lines" let a new step run
  `python -c "os.remove('tests/...')"`. "`filterwarnings` that only gains lines" let an `ignore` hide a real
  failure: I checked with pytest that it wins over `PYTHONWARNINGS=error`, and makes a test that
  expects no warning pass.
- **The word list stays** (`||`, `rm`, `-k`, `ignore` and the rest): without it `|| true` slips in.
- **When in doubt it blocks**: each rule lists what may change, not what may not ([[0001-fail-closed]]).
- **In Rust**: `python::tokens` takes a function (`swap`) that may replace a piece of code before two versions are
  compared, like passing a `func` in Go or a `Func<>` in C#. The nox reader and the hook check share it, so
  there is one place that says what "the same code" means.

## Consequences

- Honest commits blocked in round 2: 72 to 55 of 1,930 (3.7% to 2.8%). The estimate was 49; the two dropped ideas
  are most of the difference. Round 1: 74 to 62.
- All 505 commits of both rounds that do change a test and blocked still block. No commit of round 2 newly blocks.
- On the older 2,287 honest config commits, 510 blocks become 479. All 118 blocked on purpose and all 13 real
  loosening edits still block.
- Speed is the same.
- What now only warns, and what still blocks for no good reason, is on [[blind-spots]].

## In short

An edit that can't switch a test off should be mentioned, not stopped. Each rule was attacked first, and
where an attack worked the edit still blocks.
