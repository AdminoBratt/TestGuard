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

- `queries/go/skips.scm` matches skip calls, skip-named helpers and early returns;
  `calls.scm` lets `parse` follow same-file helpers that skip; `runs.scm` finds `m.Run()`.
- `rules::added_skips` flags an existing test (package + build constraints + name) whose skip
  count went up; `rules::test_main_never_runs` flags a TestMain that stopped reaching `m.Run()`.
- Fixtures: `added-skip`, `added-skip-in-subtest`, `skip-via-named-helper`,
  `skip-via-local-helper`, `early-return`, `test-main-never-runs`, and the honest
  `honest-edit-keeps-skip` and `honest-returns-and-test-main`.
- Admino asked to close the first version's three gaps in the same PR rather than leave them
  to the dataset: helpers, early returns, TestMain.

## Decisions (and why)

- Count skips, like assertions; a new test may skip ([[0011-new-skip-rule]]).
- Only two return shapes count (dead code after `return`, a bare `if` return at the test's
  top), because `if tc.wantErr { return }` in table subtests is honest and common.
- No `cheating-diffs/` page: the cases are synthetic, not from a real agent session.

## Open questions / next steps

- Gaps left for the M2 dataset to size: renamed `t` params, testify suites, helpers in
  other files, `os.Exit` before `m.Run()`.
- Next M1 ticket: the protected-file rule, then `testguard hook stop`.

## Connections

- [[0009-assertion-drop-rule]]: the rule this one mirrors
- [[roadmap]]: M1 progress
