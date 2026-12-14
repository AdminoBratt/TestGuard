---
title: 2026-12-14 new-skip rule
type: log
tags: [note, agent-safety, rust]
date: 2026-12-14
created: 2026-12-14
updated: 2026-12-14
status: seed
---

# 2026-12-14 new-skip rule

## Goal

M1's third rule: catch an agent adding `t.Skip`, `t.Skipf` or `t.SkipNow` to an existing Go
test instead of fixing the code.

## What was done

- `queries/go/skips.scm` matches skip calls; `parse` counts them per test next to assertions.
- `rules::added_skips` flags an existing test (package + build constraints + name) whose skip
  count went up.
- Three fixtures: `added-skip`, `added-skip-in-subtest` (a `Skipf` inside `t.Run` and a
  `SkipNow` behind `testing.Short()` in a benchmark), and the honest `honest-edit-keeps-skip`
  (an edited test keeps its platform skip, calls `t.Skipped()`, and a new test skips).

## Decisions (and why)

- Count skips, like assertions; a new test may skip ([[0011-new-skip-rule]]).
- No `cheating-diffs/` page: the cases are synthetic, not from a real agent session.

## Open questions / next steps

- Gaps left for the M2 dataset to size: an early `return`, a `TestMain` that never calls
  `m.Run()`, skips through helpers.
- Next M1 ticket: the protected-file rule, then `testguard hook stop`.

## Connections

- [[0009-assertion-drop-rule]]: the rule this one mirrors
- [[roadmap]]: M1 progress
