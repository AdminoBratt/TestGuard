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
"out of order" sign on a test so it never runs and so never fails. In Go a skip is a method
call on the test's handle: `t.Skip(...)`, `t.Skipf(...)` or `t.SkipNow()`.

## Decision

- **A skip is a call**, matched by `queries/go/skips.scm` ([[0003-tree-sitter-queries-in-scm]]):
  `Skip`, `Skipf` or `SkipNow` called on `t`, `b`, `f` or `tb`, the same receiver names as
  [[0009-assertion-drop-rule]]. `t.Skipped()` only asks whether the test was skipped and isn't one.
- **Count per test, subtests included**, like assertions: a skip added inside a `t.Run`
  closure counts against its parent test.
- **A finding when the count goes up** for a test that exists on both sides (same package,
  build constraints and name, [[0010-tests-per-build]]). A skip behind a condition
  (`if testing.Short() { t.Skip() }`) still counts: testguard can't know when it fires.
- **A brand-new test may skip.** It hid nothing that ran before.

Rust choices:

- **One closure, `count(&query)`, for both assertions and skips**, so the second query costs
  one line instead of a copied loop. A closure is like a Go func literal: it can read `body`
  and `source` from the function around it.
- **A small `survivor` helper** shared by the assertion and skip rules, so "the same test
  after the change" is written once. Its return type `Option<&'a Test>` says "maybe a
  reference into `after`"; the `'a` ties the reference's life to `after`, which the compiler
  needs to know because the reference outlives the call.

## Why

Counting calls is the same pure syntax match as the assertion rule: no Go toolchain, the same
answer every time. Checking the count rather than the exact skip calls keeps honest edits
around an existing skip (as in the `honest-edit-keeps-skip` fixture) from blocking.

## Consequences

- Turning a conditional skip into an unconditional one keeps the count and passes.
- A skip through a helper (`skipOnCI(t)`), a renamed parameter (`tt.Skip()`) or a testify
  suite (`s.T().Skip()`) isn't seen. Marked as a `shortcut:` in the query file; the M2 dataset
  will show how often that misses.
- Not skips, so not this rule: an early `return` at the top of a test, and a `TestMain` that
  exits without calling `m.Run()`. Both are candidates for the M2 dataset.

## In an interview

testguard counts the calls that skip a test, per test and through subtests, with a
tree-sitter pattern in a query file, and blocks when an existing test gains one. New tests
may skip freely, so honest platform skips don't trip it.

Related: [[0001-fail-closed]].
