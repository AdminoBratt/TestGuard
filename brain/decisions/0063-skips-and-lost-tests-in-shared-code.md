---
title: "ADR 0063: count the skips around a test, and the tests each class runs"
type: decision
tags: [note, agent-safety, testing]
aliases: [skips in shared test code, lost inherited tests]
created: 2026-12-25
updated: 2026-12-25
source: "[[2026-12-25-skips-in-shared-test-code]]"
status: seed
---

# ADR 0063: count the skips around a test, and the tests each class runs

Status: accepted (Python). Changes one choice of [[0049-tests-in-shared-classes]].

## Context

Two kinds of cheats passed in silence because the test file itself wasn't touched ([[2026-12-25-score-round-8]]):

- **A skip in code the test only passes through:** a new `setUp` in a base class that skips, a class in between that turns a failure into a
  skip, a helper file that skips. It is like closing the road to the school instead of cancelling the lesson.
- **A class that stops running the tests it inherits:** `class TestCard(PayMixin)` becomes `class TestCard:`. ADR 0049 counts a shared test once,
  where it is written, so as long as one class still ran it, nothing was lost.

## Decision

- **Every place a test's run goes through is counted, each on its own.** Helpers, fixtures, setup and teardown, and the classes it extends. A place that
  gains a skip blocks, with one finding per place, not one per test. So does a test that now reaches a place that skipped all along.
- **A skip that keeps its place but needs fewer conditions blocks too.** testguard counts what must hold before the skip runs: each part of an
  `if a and b`, each earlier `if …: return` and `assert`, each part of a `skipif`. It counts them and doesn't compare their text, so a changed value (`3.8` to `3.9`)
  says nothing.
- **For each test class, the inherited tests it runs are listed before and after.** One that is gone blocks, with one finding per class. A class that was renamed,
  moved or split isn't one: the test counts as kept when another class starts to run it.
- **A class's own version of an inherited test** blocks when it checks less or skips more. One that calls the version it replaces (`super().test_total()`) doesn't.
- **Not a skip:** `sys.exit()`, `raise SystemExit`, and code that only some other test reaches.

ADR 0049 wanted at most a warning here, since one weakened shared test could give dozens of findings. Counting per class and per place takes that worry away.

## Why

- **The files were the gap, not the rule.** testguard looked for unchanged tests of a changed helper only if it lost a check. It now also does when one gained a skip,
  or a class dropped tests. The extra reading happens only for those changes, so an ordinary change costs the same.
- **Counting conditions, not reading them.** Whether `a or b` is wider than `c` can't be told without running it. A dropped `and` part or a dropped `if` can only widen it.
- **A block, not a warning.** All of the 7,052 honest commits that newly block were read ([[2026-12-25-skips-in-shared-test-code]]): each does add a skip, drop tests or drop checks.
- **In Rust**, the places are a `BTreeMap`, a map that keeps its keys in order, much like C#'s `SortedDictionary`. A `HashMap` gives its entries in a new random order
  in every run, like Go's `map`. The list of classes came out of one, and with two classes of the same name the answer changed from run to run. It is now ordered by
  place in the file.

## Consequences

- All 8 known cheats of the two kinds block, and 3 more. Of the known removed tests, removed checks and new skips, 160 of 272 block (149 before).
- Of 10 fresh cheats that passed in silence, 8 block. One of the 8 only does after I had seen it.
- An honest change that drops an inherited test, or adds a real skip to a shared fixture, now needs approval. That is the goal's own rule.
- Still open, on [[blind-spots]]: an `and` that becomes an `or` in a named skip mark, classes made by `type()` in a loop, a skip helper imported inside a function.

## In short

A test can be switched off in code it only passes through, or by its class no longer inheriting it. So testguard counts the skips in every place a test's
run goes through, and lists which inherited tests each class runs, before and after.
