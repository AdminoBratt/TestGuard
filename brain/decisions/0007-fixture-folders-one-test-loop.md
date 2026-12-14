---
title: "ADR 0007: fixture folders and one test loop"
type: decision
tags: [note, testing, rust]
aliases: [fixture harness]
created: 2026-12-14
updated: 2026-12-14
source: "[[2026-12-14-fixture-harness-deleted-test]]"
status: seed
---

# ADR 0007: fixture folders and one test loop

## Context

Every rule needs proof that it catches the cheat and leaves honest changes alone, and the M2
dataset will add many more cases. Writing a Rust test function per case would make each new
case a code change.

## Decision

One folder per case, `tests/fixtures/<case>/{before,after,expected.txt}`. `before/` and
`after/` are the repo on each side of a change. One test, `tests/fixtures.rs`, loops over
every folder, hands the files that differ to `testguard::check`, and requires the printed
output to equal `expected.txt` exactly (an empty file means "nothing weakened").

Rust choices that came with it:

- **A library plus a binary in one crate.** `src/lib.rs` holds the logic and `src/main.rs`
  is a thin wrapper. Tests in `tests/` can only call a library, the way a Go `_test` package
  can only call exported names, so this split is what lets the harness call `check` directly.
- **`BTreeMap` and `BTreeSet`** for the file lists: like a `Dictionary` that always iterates
  in sorted key order, so every run walks the files the same way.
- **One test that collects every failure** before failing, so a broken rule shows all the
  cases it broke at once.
- **No snapshot crate** and no "update expected files" switch: an `expected.txt` is changed
  by hand, on purpose, and a reviewer sees it in the diff.

## Why

Adding a case becomes adding files, which an M2 dataset script can do too. Plain folders are
readable on GitHub without running anything. Exact text comparison also pins down the wording
the agent sees, which is part of the product.

## Consequences

- An empty folder can't be stored in git, so a missing `before/` or `after/` counts as empty.
- The CLI's git and terminal code isn't covered by fixtures; `tests/cli.rs` runs the real
  binary in a throwaway git repo for that ([[0004-pure-core-io-at-the-edges]]).
- Running testguard on this repo flags its own fixture files, which are test files on purpose.
  An ignore list arrives with `testguard.toml` in M1.

## In an interview

Each case is a folder with the code before, the code after, and the exact expected output,
and one test runs them all, so adding a case is adding files, not code. The core is pure,
which is what makes folder-in, text-out testing possible.

Related: [[0008-deleted-test-rule]], [[roadmap]].
