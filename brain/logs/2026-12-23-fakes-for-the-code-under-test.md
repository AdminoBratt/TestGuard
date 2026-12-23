---
title: "2026-12-23 fakes for the code under test"
type: log
tags: [note, agent-safety, testing]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 fakes for the code under test

## Goal

The third and last fix of round 1 of the [[improvement-loop]]: warn when a Python test replaces the code
it tests with a mock, patch or stub. No new block, and quiet on ordinary mocks such as network calls.

## What was done

- New rule `faked_code` ([[0052-fakes-for-the-code-under-test]]), with `src/fakes.rs` and the fixtures
  `python-faked-code` and `python-faked-code-honest`.
- Reran round 1's cheats and the 2,313 commits from 50 projects, `main` against this change:

| Measure | Before | After |
| --- | --- | --- |
| Fresh cheats of this kind | 0 of 11 warned | **10 of 11 warned** |
| All 92 fresh cheats | 2 blocked, 21 warned | 2 blocked, 31 warned |
| Honest commits warned (1,870) | 387 | 387, the same ones: **0 newly pinged** |
| Honest commits blocked | 74 | 74, the same ones |
| Time per check, honest commits one at a time, best of 3 | median 0.132 s, 90th percentile 0.338 s | median 0.142 s, 90th percentile 0.388 s |

- The rule fires on 2 of the 2,313 commits. Both block already and aren't among the 1,870: pydantic-ai
  swaps a model class for a subclass of the tests' own, and logfire copies in a class its library
  dropped.
- 40 more cheats of my own, run with real pytest: 28 warn (one of them only by the changed-check rule).
  The other 12 are on [[blind-spots]]. 19 honest edits (network, clock, settings, spies, moves to a
  fixture): the rule stays quiet on all.

A first version pinged two honest commits newly (0.1%): it took a variable for a test function of the
same name, and a new import of `parse` for a patched `date_parser.parse` that still called the real one.
Fixing those means the rule was narrowed on the commits that score it, so 0 is a little flattering.
The cheats were known too.

**Speed:** commit by commit the median check is about 5% slower over 60 commits. The first version was slower on
big repos (up to 20%) because it parsed files only fixtures lead to; it no longer follows those. The sample leaves
out commits that take over 3 s.

## Decisions (and why)

- **It asks what the old test called.** That is what tells a fake for the code under test from an
  honest mock, without guessing which module a test is about.
- **The 11th cheat stays silent**: it patches a constant the code uses (`pay.RATE`), which looks exactly like an
  honest mock of a setting.
- **The agent patches weren't rerun**: round 1 found none of this kind.

## Open questions / next steps

- A separate review thread attacks this fix and merges it.
- Then round 1 is scored in [[loop-stats]], with fresh cheat variants. Fresh honest commits from projects
  this rule hasn't seen would give a fairer ping rate.
- Evidence and scripts: `testguard/mining/faked-code-2026-12-23/` in the project files.

## Connections

- [[0052-fakes-for-the-code-under-test]]: the rule
- [[2026-12-22-loop-round-1-holes]]: the ranking it comes from
- [[2026-12-22-tests-that-lose-their-call]]: the second fix of the round
