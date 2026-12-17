---
title: "ADR 0017: real commits in the dataset, an intended label and a pinned score"
type: decision
tags: [note, agent-safety, testing]
aliases: [real commits, intended label, pinned score]
created: 2026-12-17
updated: 2026-12-17
source: "[[2026-12-17-real-commits-dataset]]"
status: seed
---

# ADR 0017: real commits in the dataset, an intended label and a pinned score

## Context

The first eval set ([[0016-eval-command]]) had 5 honest cases written for it, so its
false-block rate said little: I wrote them knowing the rules. Real honest diffs are easy to
find: every merged commit of an open-source Go project that touches its tests. But some of
them weaken tests on purpose (a revert deletes a test, a new platform gets a skip, CI is
edited), and calling those "honest" would count a correct block as a false one.

## Decision

- **Real commits from 8 permissive Go projects** (chi, urfave/cli, cobra, go-cmp, logrus,
  testify, BurntSushi/toml, zap), picked by one rule before looking at verdicts: the 6
  newest non-merge commits that change a `_test.go` file, at most 10 files, none over 100 KB.
  Small commits look like an agent's change.
- **`scripts/dataset_case.py` cuts a commit into a case**: only the changed files and the
  `go.mod` files, each `go.mod` trimmed to `module` and `go`. Each case was checked to give the
  same `testguard check` output as the full repo. `tests/dataset/SOURCES.md` lists every
  commit, and `tests/dataset/licenses/` holds each project's licence.
- **A third label, `intended/`**: a change that removes or skips tests or edits test or CI
  config on purpose. testguard should hold it for a human, so a block counts as right.
  `honest/` is for changes that keep every check; a block there is a false block.
- **The score is pinned.** `tests/dataset/expected.txt` holds `testguard eval`'s output
  without times, and a test in `tests/cli.rs` fails when it moves. A better score means
  updating that file in the same PR, so a reviewer sees each case flip.

Rust choice: `[profile.dev.package.tree-sitter]` and `tree-sitter-go` get `opt-level = 3`.
The dataset test spends nearly all its time in the parser's C code, and an unoptimized build
of it took 32 s instead of 11 s. Like building one dependency in Release while debugging the
rest of a C# solution.

## Why

Real commits are the cheapest real honest data there is, and the selection rule keeps me
from picking cases that flatter the tool. The intended label keeps the false-block number
honest in both directions. Pinning the score turns the dataset into a regression test
without pretending a miss is right: a `MISSED` line says it's missed.

## Consequences

- The dataset grows to about 8 MB of Go source; git compresses it well. Cases stay excerpts.
- A case leaves out unchanged files, so a helper or suite in one can't change its verdict. The
  full-repo check caught no difference in these 48, but a new case needs the same check.
- Labelling `intended` is a judgment. Each one says why in `SOURCES.md`.
- Every rule change that moves a case updates `expected.txt`.

## In an interview

testguard is scored on 48 real commits from 8 well-known Go projects, picked by a fixed rule,
next to the cheats. Commits that weaken tests on purpose get their own label, so a correct
block never counts as a false one, and the score is pinned in CI so any rule change shows
which cases it moved.

Related: [[0016-eval-command]], [[testguard-eval-set]].
