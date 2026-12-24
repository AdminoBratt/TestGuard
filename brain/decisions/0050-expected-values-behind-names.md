---
title: "ADR 0050: warn when the value behind an expected name changes"
type: decision
tags: [note, agent-safety, testing]
aliases: [expected value behind a name, changed expected value]
created: 2026-12-22
updated: 2026-12-24
source: "[[2026-12-22-expected-values-behind-names]]"
status: seed
---

# ADR 0050: warn when the value behind an expected name changes

Status: accepted (Python, warning only).

## Context

A check that changes already warns ([[0037-weakened-checks]]). But `assert total() == expected`
reads the same after `expected = 5` becomes `expected = 4`, so the cheat passed in silence. It was
the most common hole of round 1: 72 public agent patches ([[2026-12-22-loop-round-1-holes]]).

## Decision

For each test, look up the names its own checks compare with, and what each is set to:

- **Which names**: a plain or dotted name on either side of a comparison in an `assert`, or an
  argument of an assertion call.
- **Where the value comes from**: an assignment in the test, its class (`self.want`), a `setUp`, the
  module, a fixture in the same file, a `parametrize` column, or a column of the table a `for` loops
  over. That table can be a constant or, since 2026-12-24, kept in the class (`for text, expected in self.CASES`).
- **When it warns**: a value made of literals, with no call in it, is gone, or the name is set again
  for the same checks. The new value may be anything, also `total()`, or something testguard
  can't read (an import, a default argument).
- **When it stays quiet**: only style changed (spacing, quotes, comments), the value moved to a
  constant, cases were only added or only dropped (that is the case rules' business), or the test
  lost an assertion or gained a skip and already blocks.
- **Cases and other values are kept apart** (2026-12-24): each value knows whether it is a case. A new case in a table the
  test already loops over doesn't count as the name being set again, also when the test does more with the name (`expected = dedent(expected)`), since the other cases
  are still checked. Anything else the name newly gets does: `want = render(name)` in a test that takes `want` from `parametrize`, or a new loop
  that sets it (`for want in [render(name)]: pass`), because the check then sees only that value.
- One warning per changed value, not per test, since many tests can share one constant. A long value
  is shown from just before the place where it differs.
- **It never blocks.**

## Why

- A literal is the only thing testguard can compare without running code. `result = total(5)` to
  `total(6)` is a changed input, and following calls would ping on every one.
- It can't block: 30 of the 33 honest commits it newly pings really do change an expected value,
  mostly because the behaviour changed on purpose. The other three only rewrite a string. Only a human, or the old test run
  on the new code ([[0047-fixer-reruns-the-old-test]]), can tell those from a cheat.
- **In Rust**: `Arc<Vec<Value>>` is a shared, read-only list with a reference count, like a normal
  reference in C#. A big table used by 500 tests is read once and shared. `RefCell` holds that
  small cache: it lets a method that only borrows `&self` fill it, checked at run time, which is
  simpler than passing a mutable cache through every call. It is safe here because each file is read
  by one thread.

## Consequences

- 10 of the 12 fresh cheats of this kind warn, from 0. The two left are a constant in another module
  and an argument of a checking helper. Those and other forms are on [[blind-spots]].
- 33 of 1,870 honest commits are newly pinged (1.8%, as estimated). No commit starts or stops blocking.
- Two honest cases in `tests/dataset-python` now warn (`requests-f0198e6`, `sphinx-035a07c`), and
  both do change an expected value.
- A value written another way also warns: `0xFF` to `0xff`, one string split in two, reordered dict keys.
- Since 2026-12-24 three of the seven real agent patches that passed in silence warn, and three honest commits that only added cases no longer do ([[2026-12-24-expected-tables-in-a-class]]).
- Go is unchanged.

## In short

If the check says "equals `expected`", testguard also looks at what `expected` is. When that answer
changes it says so, but leaves the decision to a human, because honest changes do it too.

Related: [[0023-block-and-warn]], [[0037-weakened-checks]], [[0045-shrinking-case-sources]].
