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
- Then Admino set a standing rule: log every blind spot on [[blind-spots]] as soon as it's
  found, and fix it in the same PR when the fix opens no new blind spot or false block. Under
  that rule this PR also fixed: renamed test handles and copies (`tt := t`), aliased and
  dot-imported testify and `assert.New` objects, testify suites (tests, assertions, skips,
  helper methods), skips made unconditional, `os.Exit(0)` or `return` before `m.Run()`, an
  Example's deleted `// Output:`, skip helpers in other files of the folder (`check` now reads
  the unchanged test files next door), and the `_linux` vs `//go:build linux` false block.
- The reviewer found five more cheats and one false block; fixed in the same PR: handles
  declared with `var`, handles through `testing.TB(t)` or `(t)`, skips taken as method values,
  `m.Run()` under `if false` or in a thrown-away closure, and the false block on a `return`
  after `m.Run()`. Two TestMain variants have only trade-off fixes and are logged on
  [[blind-spots]]. Fixtures: `skip-through-other-handle-forms`, `test-main-run-never-reached`,
  honest `honest-test-main-shapes`.
- Queries are compiled once per run (`LazyLock`): 82 ms down to 35 ms on a two-file change.
- Fixtures added for each: `renamed-test-handle`, `testify-alias-and-object`, `testify-suite`,
  `suite-helper-method`, `dot-import-copy-and-example`, `skip-helper-in-other-file`,
  `skip-made-unconditional`, `test-main-exits-early`, honest `honest-same-build-other-label`;
  plus a CLI test for reading helpers from unchanged files.

## Decisions (and why)

- Count skips, like assertions; a new test may skip ([[0011-new-skip-rule]]).
- Only two return shapes count (dead code after `return`, a bare `if` return at the test's
  top), because `if tc.wantErr { return }` in table subtests is honest and common.
- No `cheating-diffs/` page: the cases are synthetic, not from a real agent session.

## Open questions / next steps

- What's still open, with each fix's trade-off: [[blind-spots]]. The one open blind spot with a
  trade-off-free fix is following helpers into other packages through `go.mod`; it's the next
  thing to do.
- Next M1 ticket: the protected-file rule, then `testguard hook stop`.

## Connections

- [[0009-assertion-drop-rule]]: the rule this one mirrors
- [[roadmap]]: M1 progress
