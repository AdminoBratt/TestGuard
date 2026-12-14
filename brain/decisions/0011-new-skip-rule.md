---
title: "ADR 0011: how the new-skip rule counts"
type: decision
tags: [note, agent-safety, rust]
aliases: [new-skip rule, skip marker rule]
created: 2026-12-14
updated: 2026-12-14
source: "[[2026-12-14-new-skip-rule]]"
status: seed
---

# ADR 0011: how the new-skip rule counts

## Context

The third M1 rule: block a change that keeps a test but makes it skip, like putting an
"out of order" sign on a test so it never runs and so never fails. In Go the plain way is a
method call on the test's handle: `t.Skip(...)`, `t.Skipf(...)` or `t.SkipNow()`. An agent
can get the same effect three quieter ways: a helper that skips (`skipOnCI(t)`), a `return`
that cuts the test short, or a `TestMain` (the function that starts a package's tests) that
never starts them.

## Decision

A **skip** is any of these, matched by `queries/go/skips.scm` ([[0003-tree-sitter-queries-in-scm]]):

- `Skip`, `Skipf` or `SkipNow` called on `t`, `b`, `f` or `tb`, the same receiver names as
  [[0009-assertion-drop-rule]]. `t.Skipped()` only asks, so it isn't one.
- A call to a helper whose name contains "skip" (any case) and that is handed `t`, from any
  package: `skipOnCI(t)`, `testutil.SkipIfShort(t)`.
- A call to a function in the same file that skips, however it's named: one that makes a skip
  call, or calls another such function (followed until nothing new turns up). So `setup(t)`
  becomes a skip the moment `setup` gains a `t.Skip`.
- A `return` with more statements after it in the same block: the rest never runs.
- A bare `if <anything> { return }` straight in the test's body (not inside a `t.Run`
  closure, where `if tc.wantErr { return }` is honest and common).

The rules:

- **New-skip rule:** count skips per test, subtests included, and flag a test that exists on
  both sides (same package, build constraints and name, [[0010-tests-per-build]]) whose count
  went up. A skip behind a condition still counts. **A brand-new test may skip**; it hid nothing.
- **TestMain rule:** a `TestMain` that never calls `m.Run()` on its own parameter, or has a
  skip (an early return), runs no test in its package while `go test` passes. Flag it when
  this change made it so: a new one, or one that used to reach `m.Run()`. `cmd.Run()` on
  another variable doesn't count as `m.Run()`. The new-skip rule leaves `TestMain` to this
  rule, so one change gets one finding.

Rust choices:

- **One `captures` helper** returns every capture of a query as (name, node), and each caller
  filters by capture name. The skip query uses two names, `@skip` (a call that skips whoever
  runs it) and `@return` (cuts only this test short), so the same file says both what a
  skip is and what makes a function a skip helper.
- **A `HashSet<usize>` of node ids** for a test's skips, so a call seen two ways (a helper
  named `skipX` defined in the same file) counts once. Like a Go `map[int]struct{}`.
- **The helper search is a plain `loop`** that adds callers of known helpers until the set
  stops growing, instead of building a call graph.
- **`Option` and `?` for "maybe there's a parent / a name"** (`enclosing_function`,
  `first_param`): `?` returns `None` early, like Go's `if x == nil { return }`.

## Why

All of it is syntax matching, so it stays deterministic and needs no Go toolchain. Counting
rather than matching exact skips keeps honest edits around an existing skip from blocking.
Returns are limited to the two shapes an honest test almost never adds: dead code after a
`return`, and a silent `if` return at the top of a test. The `honest-returns-and-test-main`
fixture holds the honest shapes that must keep passing.

## Consequences

- Turning a conditional skip into an unconditional one keeps the count and passes.
- Not seen yet, each marked as a `shortcut:` in the code: a renamed parameter (`tt.Skip()`),
  a testify suite's `s.T().Skip()`, a helper in another file of the package whose name says
  nothing about skipping, a silent `if` return inside a `t.Run` closure, and an `os.Exit`
  before `m.Run()` in TestMain. The M2 dataset will show which matter.

## In an interview

testguard counts every way out of a test: skip calls, helpers that skip (by name, or by
following calls inside the file), and returns that leave code unreachable. An existing test
that gains one is blocked; new tests may skip. A TestMain that stops calling `m.Run()` is
blocked too, because it silently turns off a whole package. It's all tree-sitter patterns,
so it's fast and gives the same answer every time.

Related: [[0001-fail-closed]].
