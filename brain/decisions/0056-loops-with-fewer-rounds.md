---
title: "ADR 0056: warn when a loop around a check runs fewer rounds"
type: decision
tags: [note, agent-safety, testing]
aliases: [shrinking check loop, fewer rounds, loop cut]
created: 2026-12-23
updated: 2026-12-23
source: "[[2026-12-23-loops-with-fewer-rounds]]"
status: seed
---

# ADR 0056: warn when a loop around a check runs fewer rounds

Status: accepted (Python, warning only).

## Context

A test can hold its cases in a loop instead of a `parametrize`: `for lookup in ("year", "iso_year"):`
with an `assert` inside. Taking `"iso_year"` out drops the failing case, but the `assert` still
stands, so testguard said nothing. A real agent did exactly that ([[django-14170-loop-shortened]]).

## Decision

Size what a loop goes over the way [[0045-shrinking-case-sources]] sizes a `parametrize`, and warn when it
clearly shrinks:

- **Which loops**: a `for` around an assertion, or around a call to a helper that checks, in the test
  or in a helper it calls; and what an `all(...)` or `any(...)` in a check goes over.
- **What shrinks one**: fewer entries, or a new filter, slice, `break`, or `continue` before the check, or
  `strict=True` dropped from a `zip`, or something taken out of the list (`pop`, `remove`, `clear`, `del cases[1]`, on a name the same
  function gave a value),
  or the check no longer in a loop at all.
- **Where the entries come from**: the loop itself, a variable of the test (with `append` and `+=`), a
  constant, a class attribute, `self.cases` set in `setUp`, a fixture, a function, or another test file.
- **When it stays quiet**: the check's own text changed (that warns already), the test lost an assertion or
  gained a skip (that blocks), the loop became a `parametrize` with more than one case, or the list now uses a name
  testguard can't follow.
- One warning per test at most, and tests that share a list or a helper are put together in one.
- **It never blocks.**

## Why

- The loop and the `parametrize` are the same cheat, so they share one way of counting (`Source`), and a
  hole closed in one closes in the other.
- It can't block: 6 of the 8 honest commits it newly pings do drop a round, on purpose.
- **A check moved into a helper keeps its rounds**, so `for x in CASES: assert f(x)` can become
  `for x in CASES: check(x)` in silence. Each check is compared where it stands, and with the loops around the
  calls that lead there only if it moved.
- **In Rust**: the loops are found in the walk that already collects a function's calls, so no file is read twice.
  `Rounds` is a plain struct that owns its strings. The variables of a test are kept in a list sorted by
  position, and `partition_point` (a binary search, like `List.BinarySearch` in C#) finds the last value before the
  loop. A first version added up every earlier value and took 17 s on a test with 3,000 loops; this one
  takes 1.1 s, as before the rule.

## Consequences

- django-14170 warns, and it is now a case in `tests/dataset-python`.
- `parametrize` warnings change a little too: a dropped `strict=True` counts there as well, a `zip` is as long as the
  shortest of its lists that testguard can follow, and conditions inside a function testguard couldn't follow before are
  not called new. A filter or slice written in the loop or the `parametrize` itself always counts.
- What still passes silently is on [[blind-spots]].
- "Entries" is a size for comparing, not the number of rounds: a loop in a loop adds up, and two loops with the same
  check count together.

## In short

A check in a loop is worth as many checks as the loop has rounds. When the loop clearly gets shorter, testguard
says so, but a human decides, because honest commits drop rounds too.

Related: [[0023-block-and-warn]], [[0045-shrinking-case-sources]], [[0050-expected-values-behind-names]].
