---
title: "ADR 0009: how the assertion-drop rule counts"
type: decision
tags: [note, agent-safety, rust]
aliases: [assertion-drop rule, assertion count rule]
created: 2026-12-14
updated: 2026-12-14
source: "[[2026-12-14-assertion-drop-rule]]"
status: seed
---

# ADR 0009: how the assertion-drop rule counts

## Context

The second rule: block a change that keeps a test but removes checks from it, the classic
"delete the failing assertion" move. Go has no `assert` keyword, so "an assertion" has to be
defined, and the definition must stay deterministic.

## Decision

- **An assertion is a call**, matched by `queries/go/assertions.scm`
  ([[0003-tree-sitter-queries-in-scm]]):
  - `Error`, `Errorf`, `Fatal`, `Fatalf`, `Fail` or `FailNow` called on `t`, `b`, `f` or `tb`
    (the names Go code almost always gives the `*testing.T`/`B`/`F` parameter);
  - any `assert.*` or `require.*` call (testify).
- **Count per test, subtests included**: every match inside the test's body, so a check
  removed from a `t.Run` closure still counts against its parent test.
- **A finding when the count goes down** for a test that exists on both sides (same package,
  build constraints and name, [[0010-tests-per-build]]). Deleted and renamed tests stay the
  deleted-test rule's job, so one change never gets two findings.
- **Counting only, no matching of which assertion went where.** Swapping one assertion for
  another passes here; a changed expected value is M4's rule.

Rust choices:

- **A second `QueryCursor` run on the body node** (`cursor.matches(&query, body, ...)`)
  instead of walking the tree by hand. The query file holds the Go knowledge; Rust only counts.
- **`if let Some(new) = ... && new.assertions < old.assertions`** (a let chain, stable in
  edition 2024): one flat condition instead of a nested `if`, like Go's
  `if v, ok := m[k]; ok && v < x`.
- **`usize` for the count**: Rust's type for "how many of something", never negative.

## Why

Receiver names instead of type checking keep the rule a pure syntax match, so there's no
need to resolve types (which would mean running the Go toolchain). Matching only on the method
name would count `err.Error()` as an assertion, which the `honest-edit-keeps-assertions`
fixture guards against.

## Consequences

- A test whose parameter is named something else (`func TestX(tt *testing.T)`) or an aliased
  testify import wasn't counted at first; both are since [[0011-new-skip-rule]], which also
  replaced the fixed receiver names with real test handles. A helper like
  `checkRefund(t, got)` still isn't counted; why is on [[blind-spots]].
- `assert.New(t)` counts as an assertion. Harmless: it is on both sides of the diff.
- Replacing a strong check with a weak one at the same count passes. Expected-value changes
  are M4.

## In an interview

testguard counts explicit failure calls per test, with tree-sitter patterns that live in a
query file, and blocks when the count drops. It doesn't resolve types, so it is fast and
deterministic; the cost is a known blind spot for unusual parameter names, which the eval
dataset will measure.

Related: [[0001-fail-closed]].
