---
title: "ADR 0045: warn when what makes a parametrize's cases shrinks"
type: decision
tags: [note, agent-safety, testing]
aliases: [run-time parametrize, shrunk case source, case generators]
created: 2026-12-22
updated: 2026-12-22
source: "[[2026-12-22-shrinking-parametrize]]"
status: seed
---

# ADR 0045: warn when what makes a parametrize's cases shrinks

Status: accepted (Python, warning only).

## Context

`@pytest.mark.parametrize("x", make_cases())` runs a test once per case, like a row in a
table-driven Go test, but the table is built while the tests run. Testguard counted only literal
lists, so cutting `make_cases()` from five cases to one passed silently. It never runs code, so
it can't know the real number. [[2026-12-22-mine-assert-helpers]] showed that warning on any
change to such a source would mostly hit honest edits (51 of 53).

## Decision

Compare the **size of the source**, not its text, and warn only when it clearly shrinks:

- **Entries**: elements of the outermost literal lists, tuples, sets and dicts, each `yield` and
  `append`, and the numbers in a literal `range`. Fewer than before warns, unless the source now
  uses a name testguard can't follow, which could supply cases of its own.
- **Gates**: slices, `filter` and friends, a comprehension's `if`, `continue`, `break`, and an
  entry or `return` under an `if`. More than before warns, unless there are more entries too.
- What follows a `return` never runs, so its entries don't count.
- The size covers everything the source uses that testguard can follow, by the same lookup as
  helper checks ([[0044-checks-in-helpers]]): the same file, its imports, a `conftest.py`. An
  unchanged test file is found when the case module it imports shrinks.
- In `pytest_generate_tests` the whole function is the source, since the values are often a
  variable in it.
- A `range` whose bounds aren't literal has no known size, and counts as a name testguard can't
  follow. Fixtures are no source: pytest calls them, a `parametrize` can't.
- An unchanged test file is read for this rule only if it mentions `parametrize`, the module and
  the shrunk name. If it, its pytest config or a test file it imports can't be read or parsed, it
  is left out. That is not a hole in [[0001-fail-closed]]: nothing in it changed, and without this rule
  testguard wouldn't have opened it.
- **It never blocks**, and gives one warning per `parametrize`, not one per test.

## Why

- A size survives honest rewrites that a text comparison flags: a generator turned into a list
  (dateutil, click), a list moved to a constant, new values at the same count.
- On 468 pairs of real releases it gave 28 warnings, in 12 pairs and 20 of 8,687 changed test
  files. About 24 are real reductions, none a cheat I could see. Blocking on that would only ping
  Admino about honest cleanups.
- **In Rust**: one walk with an explicit stack (`case_source`) returns a plain struct of counts
  and names. `Helpers` got a function pointer, `defines: fn(&Code, &str) -> bool`, so one lookup
  serves both functions and case sources; it's a `Func<Code, string, bool>` in C# terms, and
  simpler than a trait for two uses.

## Consequences

- An agent that reads this can dodge it, for example by adding any unknown name while cutting
  the list. Accepted for a warning.
- What still passes silently is on [[blind-spots]].
- "Entries" in the message is a size for comparing, not the number of cases pytest runs.

## In short

Testguard can't run the code that makes test cases, so it measures how much that code could
make. When that clearly shrinks, by fewer entries or a new filter, the agent gets a warning.
