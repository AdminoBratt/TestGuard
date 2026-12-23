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
  `python-check-around-test-honest`), two after the review (`python-check-around-test-wrapped`,
  `python-check-after-test-plugin`), and a CLI test for test files that didn't change themselves.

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
  The decorator's file isn't in parsel, whose history was cut out of scrapy's; the same commit in scrapy (`5f0d5a1653`)
  warns since the review.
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
- **The set-aside cheats stayed unopened**, so scoring round 3 is still a fair test.

## After the review

The review thread ran 85 cases of its own and 1,284 more commits that touch a fixture or teardown
(`testguard/mining/review-pr135-2026-12-23/`). Changed because of it:

- A check that moves into a **decorator**, a **context manager** around the `yield`, or an autouse fixture of a deeper
  `conftest.py` warns instead of blocking. An agent could already get that warning through a new fixture, so no
  path became silent.
- Checks handed over in **`asyncSetUp`** and fixtures in a module named by **`pytest_plugins`** were not seen. They are now.
- `autouse=True` dropped in a file that a conftest.py or test imports from, or a plugin, was silent. It blocks now
  (second look, `c3.py`).
- Renaming the test in the same change, and four rarer tricks, stay silent and are on [[blind-spots]].

Run again after the changes: the reviewer's 85 cases went from 45 blocked, 21 warned and 19 silent to 44, 25 and 16;
mine stayed the same but for one check moved to a deeper `conftest.py`, which now warns as asked (so 52 of my 61
cheats block, 6 warn, 3 pass). All 3,863 honest commits of rounds 2 and 3 got the same output, and so did the 949
picked ones, except for more warnings on two that were blocked already. Speed is the same (35 commits: sum 12.8 s before
and after; 1,500 tests under one decorator with 200 asserts 0.32 to 0.43 s). After the second look I reran the 576
commits of both rounds whose changed files mention `autouse` or `usefixtures`, the only ones it can affect, and the
949: no change.

## Open questions / next steps

1. The review thread checks the second round of changes and merges it.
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
