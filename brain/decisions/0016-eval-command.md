---
title: "ADR 0016: testguard eval and the dataset layout"
type: decision
tags: [note, agent-safety, testing]
aliases: [eval, testguard eval, dataset layout]
created: 2026-12-17
updated: 2026-12-17
source: "[[2026-12-17-eval-command]]"
status: seed
---

# ADR 0016: testguard eval and the dataset layout

## Context

M2 needs numbers: how many cheating diffs testguard catches, how many honest diffs it blocks,
and how long the Stop hook takes ([[roadmap]], capability 9 on [[product-vision]]). The
fixtures can't give them. Each fixture was written to make a rule pass, so scoring on them is
like grading a student on the exam they wrote themselves. And a fixture's `expected.txt` pins
today's output, so a missed cheat would have to be pinned as "no findings", which reads as
approving the miss.

## Decision

- **A separate dataset in `tests/dataset/`**: `cheating/<case>/` and `honest/<case>/`, each
  with `before/` and `after/`, the same tree format as fixtures but with no `expected.txt`.
  The folder a case sits in is its label. A missed cheat stays in `cheating/` and simply
  scores as missed.
- **`testguard eval <dir>`** runs every case and prints one line per case (`caught`, `MISSED`,
  `passed`, `BLOCKED` and its time), then the catch rate, the false-block rate and the median
  and slowest time. It exits 0 when it ran, 2 when it couldn't, and an empty dataset is an
  error, not a perfect score.
- **Each case runs the hook's real path**: a throwaway git repo with `before/` committed on
  `main` and `after/` left uncommitted in the working tree, then `diff::changed_files` and
  `check`, timed. An error counts as blocked, as it does in the hook ([[0001-fail-closed]]).
  So git, file selection and parsing are all in the number, and only process start is not.
- **The dataset lives in the repo and is in `testguard.toml`'s ignore list**, like
  `tests/fixtures/` ([[0015-ignore-list]]): it's full of cheats on purpose. That covers the
  Python sets too (`tests/dataset-python/` and `tests/dataset-python-heldout/`).
- **Each cheating case has a page** in `cheating-diffs/`, which says where it comes from. A case
  ported from a paper says it's ported.
- The first 12 cases are on [[testguard-eval-set]].

Rust choices:

- **The eval is a module of the library (`src/eval.rs`), not a separate binary or test.** A
  test runs in a debug build and can't print a report people read; a subcommand times the
  release build that users install. Like a `go test -bench` that ships with the tool.
- **No temp-dir crate.** `std::env::temp_dir()` plus the process id, removed at the end, as
  `tests/cli.rs` already does; one less dependency.
- **`std::env::set_current_dir`** into each case's repo, because `diff::changed_files` works on
  the current folder, as in the hook. Changing a process-wide setting is fine in a CLI that
  does one thing at a time; it moves back before deleting the scratch folder.
- **`let [a, b] = totals[..] else { unreachable!() }`**: a slice pattern, like destructuring a
  two-element array in C#, that names both totals at once.

## Why

Same format as fixtures, so a case is as easy to write as a fixture. Running each case through
git instead of feeding the files in directly measures what the hook really does: the git calls
are most of its time, and which files git hands over decides what the rules can see.

## Consequences

- The numbers are only as good as the dataset. The first 12 cases are ported or written for it,
  not recorded from real sessions, and say so. Growing it with real diffs is the next M2 work.
- Hook time depends on the machine and its git. In the cloud container git runs behind a
  wrapper script: the first 12 cases took a median of 176 ms through it and 13 ms with plain
  git (`/usr/bin` first on `PATH`). The published number has to come from a plain machine.
- A missed case is a [[blind-spots]] row; when a rule starts catching it, the score moves and
  nothing else needs editing.

## In short

testguard has its own scoring command: it replays labelled cheating and honest diffs through
the same git path the Stop hook uses and prints the catch rate, the false-block rate and the
time. The dataset is kept apart from the rule fixtures, so the tool is never graded on the
examples it was built from.

Related: [[0007-fixture-folders-one-test-loop]], [[0014-stop-hook]].
