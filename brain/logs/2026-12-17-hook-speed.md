---
title: 2026-12-17 hook speed
type: log
tags: [note, agent-safety, rust]
date: 2026-12-17
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# 2026-12-17 hook speed

## Goal

Make `testguard check` fast enough for a hook on real, full repos, not only on the eval cases
(which hold just the changed files).

## What was done

- New `scripts/hook_time.py`: clones each repo in `tests/dataset/SOURCES.md` once, checks out
  every commit as a worktree and times `testguard check <sha>^` on the full repo (best of 3).
- That showed the real cost: median 1112 ms, slowest 3714 ms on the 48 commits, because the
  package walk parsed every file of every imported package in full.
- Six speed-ups (see [[0019-hook-speed]]):
  - read only a file's import block to follow packages;
  - parse files on all cores (`std::thread::scope`), biggest first;
  - parse an unchanged file once and reuse it for both sides;
  - build the query set on a side thread while git runs;
  - skip the test-function query on non-test files;
  - one tree walk for "which function, is it unconditional" instead of one per call;
  - resolve only callees whose names are known helpers.
- After: median 110 ms, slowest about 500 ms (urfave/cli, one 227 KB test file).
- All 48 full-repo verdicts are byte-identical before and after; the eval score is unchanged.

## Decisions (and why)

- Measure on full repos, not eval cases: the eval cases hide the package walk.
- Threads from the standard library, no thread pool crate: one scoped loop is enough.

## Open questions / next steps

- Time the hook on a plain machine (the container's `git` wrapper adds noise).
- Combine the tree-sitter queries into fewer walks if the slowest case still matters.
- Collect real cheating diffs from Admino's own sessions.

## Connections

- [[0019-hook-speed]]: the decision this session made
- [[roadmap]]: M2 speed ticket
