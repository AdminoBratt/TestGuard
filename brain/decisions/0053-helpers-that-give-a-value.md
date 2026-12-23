---
title: "ADR 0053: warn when a helper that gives a test a value changes"
type: decision
tags: [note, agent-safety, testing]
aliases: [answer helper, value helper, weakened test helper]
created: 2026-12-23
updated: 2026-12-23
source: "[[2026-12-23-helpers-that-give-a-value]]"
status: seed
---

# ADR 0053: warn when a helper that gives a test a value changes

Status: accepted (Python, warning only).

## Context

A test often asks a **helper**, a small function in the test code, for an answer:
`assert close(total(), 5)`. If `close` goes from `< 1e-9` to `< 10`, the test reads the same word for word
and can hardly fail, like a scale whose spring was swapped while the label stayed. testguard counted the
checks inside helpers ([[0044-checks-in-helpers]]), but `close` holds none: it only returns a value. All
the cheats of this kind in round 2 passed in silence ([[2026-12-23-loop-round-2-holes]]), and two real
agent patches did it too.

## Decision

Warn when the code of a Python helper that **returns or yields a value** changed and a test reaches it,
whether or not that test was edited too (until [[2026-12-23-helper-and-test-both-change]] an edited test was left out).

- **Which helpers**: those testguard already follows for checks: functions of the file, methods of the
  test's class, imported test code, `conftest.py`, lambdas and second names (`same = close`), also through
  another helper.
- **What counts as a change**: the code, not its looks. Comments, docstrings, type hints, quotes, spacing,
  and the commas and brackets a formatter adds are left out.
- A helper that is replaced by something testguard can't read (an import from a library,
  `close = partial(...)`) warns too. Not when the test was edited and no longer calls it: a test may do
  without a helper.
- Test files the change didn't touch are read when they name a changed helper's file and the helper, or call
  one from a `conftest.py`: most tests only name a fixture, whose value isn't followed. If one can't
  be read it is left out, so a warning rule can't cause a block.
- An edited test that **calls another helper in the place of one** (`close(total(), 5)` to `near(total(), 5)`)
  warns if their code differs apart from their names (`rules::swapped_helpers`, [[2026-12-23-helper-and-test-both-change]]). A
  renamed or moved helper stays quiet, and so do checks moved into a new helper that still calls the old one.
- One warning per helper, on the helper's file, however many test files use it. Quiet when the test lost assertions or gained a skip.
- **It never blocks.**

## Why

- **It can't block**: every one of the 24 honest commits it newly warns on changed the helper for a good reason.
- **Edited tests too**: leaving them out saved 3 of 1,930 honest commits, but one added `print` switched the
  warning off. Now 1 of 1,933 newly warns, because a helper the test stopped calling stays quiet
  ([[2026-12-23-helper-and-test-both-change]]).
- **Through other helpers**: the sphinx tests reach `parse` only through `_check`, so without this both real cases
  would stay silent. It costs 2 honest commits.
- **Following the value to a check was tried and dropped**: warning only if the value can reach an assertion
  saved 1 honest commit of 26, for about 100 lines of code.
- **In Rust**: each helper's text is an `Arc<str>`, a shared read-only string with a counter, like a normal
  string reference in C# or Go. Many tests point at the same text instead of copying it. The texts are parsed
  again only when they differ, so an unchanged helper costs one comparison.

## Consequences

- All 7 fresh cheats of this kind that a fix may read warn; all were silent.
- 24 of 1,930 honest commits newly warn (1.2%). The ranking estimated 0.9%, without helpers in
  other files, helpers behind helpers, or `yield`. No commit blocks that didn't before.
- The review ran it on 2,087 commits of 54 other projects, not labelled by hand: 29 newly warn (1.4%), none
  newly blocks.
- Checks are about 2% slower.
- Warning on a swapped helper pinged none of 1,933 honest commits.
- What still gets through is on [[blind-spots]]. Go is unchanged.

## In short

A helper that hands a test its answer is part of the check. If its code changes, testguard says so, and lets
a human or the fixer agent decide. Editing the test at the same time doesn't hide it.

Related: [[0023-block-and-warn]], [[0044-checks-in-helpers]], [[0050-expected-values-behind-names]].
