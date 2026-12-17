---
title: "testguard project hub"
type: map
tags: [note, agent-safety]
aliases: [project hub, the project, testguard]
created: 2026-12-14
updated: 2026-12-17
status: growing
---

# testguard project hub

The one page to open for the state of the project: what it is, where it stands, what was
decided and why. Claude keeps it current at the end of every work session (see the repo's
`CLAUDE.md`).

## Goal

A fast, deterministic Rust CLI that stops AI coding agents from making tests pass by
weakening the tests. It sits in Claude Code's hooks and in CI. It is also a public portfolio
project tied to my AI-security-lab work.

**North star: [[product-vision]].**

## Status

**Current focus:** M2, the dataset and baseline. `testguard eval` and the first 12 cases are built (PR 14); on them testguard catches 3 of 7 cheats and blocks 1 of 5 honest diffs. M0 and M1 are done, with every known gap on [[blind-spots]]. Status checked 2026-12-17.

The plan and the live status of every milestone are on [[roadmap]], the single source of truth.
This page doesn't repeat them.

## Key decisions

Newest first. Each links to the log where it was made; architecture choices also have an ADR
in `decisions/`.

- 2026-12-17: The eval dataset lives in `tests/dataset/`, apart from the fixtures, with the
  label as the folder; `testguard eval` replays each case through a real git repo and times it;
  the first cheating cases are ported from ImpossibleBench and EvilGenie and say so
  ([[0016-eval-command]]) ([[2026-12-17-eval-command]])
- 2026-12-16: Claude Code ends the turn after 8 Stop hook blocks in a row; the cap stays on,
  because without it an intended test change loops until Esc; revisit with approvals (M3)
  ([[2026-12-16-recorded-stop-hook-session]])
- 2026-12-16: `testguard.toml` gets an `ignore` list, read from the merge base so only a
  merged edit counts; findings under it are dropped after the rules run. The base branch stays
  on the command line ([[0015-ignore-list]]) ([[2026-12-16-ignore-list]])
- 2026-12-16: Work pauses after PR 10, with all M1 code merged, until I say go
  ([[2026-12-16-m1-code-done-session]])
- 2026-12-16: `testguard hook stop` is the Stop hook: findings on stderr with exit 2, run in
  `CLAUDE_PROJECT_DIR`, the stdin JSON ignored so the agent is sent back every time; the README
  config ends in `|| exit 2` so a missing binary blocks ([[0014-stop-hook]]) ([[2026-12-16-stop-hook]])
- 2026-12-16: Protected files are a fixed list in code (CI, runner config, Claude Code
  settings and hook scripts, `testguard.toml`); any edit to one is a finding
  ([[0013-protected-file-rule]]) ([[2026-12-16-protected-file-rule]])
- 2026-12-14: From PR 6 on, a reviewer session reviews and merges each PR; it squash-merges
  directly when the PR is already mergeable, since GitHub won't turn on auto-merge then
  ([[2026-12-14-m1-rules-session]])
- 2026-12-14: Skip helpers are followed across the module through go.mod, only through files
  that import `"testing"`; other modules aren't read ([[0012-follow-helpers-across-the-module]])
  ([[2026-12-14-cross-package-helpers]])
- 2026-12-14: Blind spots are logged on [[blind-spots]] as soon as they're found, and fixed in
  the same PR when a fix opens no new blind spot or false block; a fix with a trade-off is
  written there instead ([[2026-12-14-new-skip-rule]])
- 2026-12-14: A skip is a `Skip`/`Skipf`/`SkipNow` call, a skip helper or an early return,
  counted per test with subtests; an existing test gaining one is a finding, a new test may
  skip; a TestMain that doesn't reach `m.Run()` is a finding
  ([[0011-new-skip-rule]]) ([[2026-12-14-new-skip-rule]])
- 2026-12-14: A test is package + build constraints + name, so same-named tests for Linux and
  Windows are checked separately ([[0010-tests-per-build]]) ([[2026-12-14-tests-per-build]])
- 2026-12-14: An assertion is a failure call on `t`/`b`/`f`/`tb` or a testify call, counted
  per test with subtests; a drop is a finding ([[0009-assertion-drop-rule]])
  ([[2026-12-14-assertion-drop-rule]])
- 2026-12-14: No Rust learning log; Rust choices are explained in the ADRs only
  ([[2026-12-14-fixture-harness-deleted-test]])
- 2026-12-14: Fixtures are folders checked by one test loop; the crate is a library plus a thin
  binary ([[0007-fixture-folders-one-test-loop]]) ([[2026-12-14-fixture-harness-deleted-test]])
- 2026-12-14: A test is package + name; a rename counts only with an identical body; an
  unparseable file blocks; no clap until a second command ([[0008-deleted-test-rule]])
  ([[2026-12-14-fixture-harness-deleted-test]])
- 2026-12-14: Rust toolchain pinned to 1.100.1 in `rust-toolchain.toml`
  ([[2026-12-14-fixture-harness-deleted-test]])

- 2026-12-14: No claude-obsidian; the vault uses obsidian-skills plus the `/brain-*` commands
  ([[2026-12-14-set-up-project]])
- 2026-12-14: Every Claude session runs `git pull --ff-only` at start, so all PCs share one
  up-to-date brain ([[2026-12-14-set-up-project]])
- 2026-12-14: Go is the v0.1 language ([[0006-go-first]]) ([[2026-12-14-set-up-project]])
- 2026-12-14: The vault lives in `brain/`; plan pages, logs, `decisions/` and
  `cheating-diffs/` are committed; `private/` and `.obsidian/` stay local ([[2026-12-14-set-up-project]])
- 2026-12-14: Fail closed, approvals outside the repo, language knowledge in `.scm` queries,
  pure core with I/O at the edges, Rust ([[0001-fail-closed]], [[0002-approvals-outside-the-repo]],
  [[0003-tree-sitter-queries-in-scm]], [[0004-pure-core-io-at-the-edges]], [[0005-why-rust]])
- 2026-12-14: Dataset and baseline move right after the MVP, before approvals and CI
  ([[2026-12-14-set-up-project]])

## How I work on it

- Ticket by ticket, ponytail on every code-changing ticket, cleanup in the same PR.
- At the end of each ticket the vault is updated (ADRs, cheating cases) in the
  same PR as the code.
- [[working-preferences]]: loaded into every Claude session
- [[architecture]]: the parts and how they fit together
- [[blind-spots]]: known blind spots and false blocks, kept as they're found

## Open questions

- Which second language for v0.4? Decide after M4.
- Exactly which published reward-hacking taxonomies feed the dataset? First pick: ImpossibleBench and EvilGenie ([[testguard-eval-set]]); more if they leave gaps.
- Where do real cheating diffs come from, besides my own sessions? Honest diffs can come from real Go repos' history.
- Where on disk do approvals live (XDG data dir vs `~/.testguard/`)? Decide in M3.
- Should a rename with a small edit stay a blocking finding? Let the M2 dataset decide.

## Logs

- [[2026-12-17-eval-command]]: M2, `testguard eval` and the first dataset
- [[2026-12-16-recorded-stop-hook-session]]: M1 done, a real session sent back by the Stop hook
- [[2026-12-16-ignore-list]]: M1, the `testguard.toml` ignore list
- [[2026-12-16-m1-code-done-session]]: the day's session: PRs 9 and 10 merged after review, all M1 code in, work paused
- [[2026-12-16-stop-hook]]: M1, `testguard hook stop` and the README hook config
- [[2026-12-16-protected-file-rule]]: M1, the protected-file rule
- [[2026-12-14-m1-rules-session]]: the day's session: PRs 3-7, the blind-spot rule, the reviewer session that merges
- [[2026-12-14-cross-package-helpers]]: skip helpers followed across the module
- [[2026-12-14-new-skip-rule]]: M1, the new-skip rule
- [[2026-12-14-tests-per-build]]: same-named tests in different builds checked separately
- [[2026-12-14-assertion-drop-rule]]: M1 ticket 1, the assertion-drop rule
- [[2026-12-14-fixture-harness-deleted-test]]: ticket 1, the fixture harness and the deleted-test rule
- [[2026-12-14-set-up-project]]: the project set up from the vision
