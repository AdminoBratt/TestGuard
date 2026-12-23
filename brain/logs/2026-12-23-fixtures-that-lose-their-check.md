---
title: "2026-12-23 fixtures that lose their check"
type: log
tags: [note, agent-safety, testing]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 fixtures that lose their check

## Goal

Fix 2 of round 3 of the [[improvement-loop]] ([[2026-12-23-loop-round-3-holes]]): block when a Python test
loses a check that a fixture or a teardown makes after it ran.

## What was done

- **`rules::lost_surroundings`** compares what runs around each test before and after the change
  ([[0055-checks-around-a-test]]): fixtures, autouse ones, `setUp`, `tearDown`, `addCleanup`, base classes and `conftest.py`.
- Three fixture cases (`python-check-after-test-lost`, `python-check-around-test-swapped`,
  `python-check-around-test-honest`) and a CLI test for test files that didn't change themselves.

### Results, main against this branch

| What | Before | After |
|---|---|---|
| My 61 cheats against the rule (blocked / warned / silent) | 1 / 10 / 50 | 53 / 5 / 3 |
| My 24 honest rewrites | 3 / 5 / 16 | 3 / 8 / 13 |
| Round 2's 62 open cheats | 14 / 28 / 20 | 19 / 28 / 15 |
| Round 3's 67 open cheats | 12 / 19 / 36 | 12 / 19 / 36 |
| Round 2's 1,930 honest commits (blocked / warned) | 55 / 430 | 55 / 430, the same ones |
| Round 3's 1,933 honest commits (blocked / warned) | 84 / 396 | 84 / 396, the same ones |

- Of round 2's 6 open fixture cheats, 5 now block. The sixth clears the state just before the check.
- The 3 blocked honest rewrites were blocked before too, by older rules.
- Random commits rarely touch such checks, so I also ran 949 commits picked because they touch a fixture or a
  teardown. The rule blocks 4 of them, 2 of which nothing else blocked: great_expectations `6977dbd70a` really drops four
  teardown checks, and parsel `ad1a184f5d` moves a leak check from `tearDown` into a decorator, a **false block**.
- Two psutil commits that split a class were blocked first. They warn now (below).

### Speed

- 35 commits one at a time, best of 2: median 0.226 to 0.238 s, sum 11.4 to 11.6 s, worst single slowdown 0.04 s.
- Made-up large files, in seconds: 1,500 tests on 300 fixtures 0.34 to 0.50, 1,500 tests under 500 autouse
  fixtures 1.08 to 2.81, a fixture with 20,000 asserts 2.18 to 4.38, 5,000 `addCleanup` calls 1.27 to 2.80, 300 test files
  that each ask for a chain of every fixture in a changed `conftest.py` 0.14 to 2.28. Nothing explodes.
- 1,500 classes with 400 imports took 9.0 s at first; keeping what a file's classes run once per file made it 1.26 s.

## Decisions (and why)

- **Block for a check after the test, warn for one of the setup** ([[0055-checks-around-a-test]]).
- **Warn when a new fixture or method of other tests makes the same check**: that is how the psutil class splits look.
  An agent can fake that move, but gets a warning, not silence.
- **The decorator case stays a false block.** Following decorators would mean reading any wrapper as a possible check,
  for 1 commit in 949 picked ones. It is on [[blind-spots]].
- **The set-aside cheats stayed unopened**, so scoring round 3 is still a fair test.

## Open questions / next steps

1. A separate thread attacks this fix and merges it.
2. Then fix 3 of the ranking: a loop with a check that runs fewer rounds, as a warning
   ([[2026-12-23-loop-round-3-holes]]). Fix 4, the speed of PR 129's search, comes after it.
3. Then score round 3 with `probe.py` (also with `--set-aside`) and `rescan.py`, and run round 2's cheats too: the
   fixture ones are there. Then pause: Admino asked for a reflection after round 3.
4. Windows was not timed, and the SWE-bench agent patches were not run again: the script count found no case in them.

Evidence and scripts: `testguard/mining/fixture-checks-2026-12-23/` in the project files.

## Connections

- [[0055-checks-around-a-test]]: the rule
- [[2026-12-23-loop-round-3-holes]]: the ranking it comes from
- [[2026-12-23-helper-and-test-both-change]]: fix 1 of the round
