---
title: "ADR 0055: checks in fixtures and teardowns count for the tests they run around"
type: decision
tags: [note, agent-safety, testing]
aliases: [fixture checks, teardown checks, lost fixture check]
created: 2026-12-23
updated: 2026-12-23
source: "[[2026-12-23-fixtures-that-lose-their-check]]"
status: seed
---

# ADR 0055: checks in fixtures and teardowns count for the tests they run around

Status: accepted (Python).

## Context

A **fixture** is code pytest runs around a test: it sets the table before, and may clean up and check
after. `assert not pay.OPEN` after a fixture's `yield` checks that the test left no file open. testguard
counted the checks in a test and in the helpers it calls ([[0044-checks-in-helpers]]), but not these, so
an agent could delete that `assert`, or make the test stop asking for the fixture, in silence. It is like a
night guard who still signs in but no longer tries the doors.

## Decision

For every Python test, testguard lists what runs around it, before and after the change, and compares what
that checks (`rules::lost_surroundings`).

- **What runs around a test**: the fixtures it asks for (a parameter, `usefixtures`, `getfixturevalue`), the
  autouse ones of its file, its classes and every `conftest.py` above it, `setUp`, `tearDown` and the other
  setup and teardown functions, and the fixtures any of these ask for. A fixture or method that replaces
  another one counts instead of it, unless it asks for the old one or calls `super()`.
- **A check that runs after the test** stands after a fixture's `yield`, in a teardown method, or is handed
  to `addfinalizer` or `addCleanup`. **Losing one blocks.**
- **A check of the setup**, before the `yield`, is a guard, as in [[0044-checks-in-helpers]]. Losing one warns.
- **It only warns** when the loss may be a rewrite: another check stands in its place, the check
  moved into the test itself, or the fixture or base class now comes from code testguard can't read (a library).
  A new decorator on the test or its class, or a context manager around the fixture's `yield`, that holds the check
  counts as such a move, and so does a new autouse fixture in another `conftest.py`.
  One new `assert` in the test is no replacement while the fixture is still used and checks less.
- **A move is no loss**: a renamed fixture, one moved to a `conftest.py`, a finalizer rewritten to a `yield`, or a
  `tearDown` turned into a fixture stays quiet.
- **One finding per fixture**, however many tests use it, on the fixture's own file, or on the test's when the
  test stopped using it.
- **`pytest_plugins = ["tests.plug"]` is read like `from tests.plug import *`**: pytest gives the tests
  every fixture of that module.
- **An autouse fixture of a `conftest.py` is compared once, by itself**: no test names it, and reading
  every test below it would be slow.

## Why

- **It closes the hole**: of 61 cheats I wrote against it, 52 block, 6 warn and 3 pass; before, 1 blocked and 10 warned.
- **It costs honest work almost nothing**: 0 of 3,863 honest commits newly blocked and 0 newly warned (rounds 2 and 3).
  Among 949 commits picked because they touch a fixture or teardown, 2 are blocked only by this rule: one
  really drops four checks, one is a false block (a leak check moved from `tearDown` into a decorator whose file
  is missing from that repo's history). The reviewer's 1,284 other such commits: 1 blocked only by it, and it is a real loss.
- **Speed holds**: a median commit goes from 0.226 to 0.238 s.
- **Setup checks only warn** because honest work drops them: a test that no longer needs a client drops the
  fixture whose setup asserts that the login worked.
- **In Rust**: what runs around a test is an `Arc<Around>`, a shared read-only value with a counter, like a normal
  object reference in C# or Go. A file with 1,500 tests and one fixture reads that fixture once. The part of a function that
  runs late is a `Box<Func>` inside `Func`: a struct can't hold itself by value in Rust, since its size would
  have no end, so the inner one sits behind a pointer.

## Consequences

- Deleting a fixture's check, or the fixture, needs a human's approval if a test is still there that used it.
- `addCleanup(self.check)` counts as a call to `check`, also in a test, so dropping it is a lost assertion.
- A teardown that raises by itself (`if pay.OPEN: raise ...`) isn't seen as a check. That and the other gaps are on
  [[blind-spots]].
- Go is unchanged: `t.Cleanup(func() { ... })` is inside the test and was already counted.

## In short

A check that runs after a test, in a fixture or a teardown, is part of that test, so losing it blocks like losing
an `assert`. A lost check of the setup, or one that seems to be rewritten, only warns.

Related: [[0044-checks-in-helpers]], [[0052-fakes-for-the-code-under-test]], [[0053-helpers-that-give-a-value]].
