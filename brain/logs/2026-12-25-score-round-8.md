---
title: 2026-12-25 score round 8
type: log
tags: [note, agent-safety, testing]
date: 2026-12-25
created: 2026-12-25
updated: 2026-12-25
status: seed
---

# 2026-12-25 score round 8

## Goal

Close round 8 ([[roadmap]]): attack its three fixes ([[2026-12-25-reworded-hooks]], [[2026-12-25-cheat-holes-round-8]], [[2026-12-25-functions-read-once]]) with fresh cheats, count every
known cheat by kind, and say where each point of the v0.1.1 goal stands before the exam. No change in `src/`.

## Where the goal stands

| Goal | Today | Met? |
| --- | --- | --- |
| **No wrong blocks:** 0 in 1,000 honest commits from projects we never tuned on | 144 of 5,733 blocked (2.5%) on commits we **did** tune on, **104 of them wrong: about 18 in 1,000**. New projects are round 9's job | **No** |
| **Every removed test, removed check or new skip blocks** | Of 272 known edits of these kinds, **149 block (55%), 40 warn, 83 are silent**. Of the 25 fresh ones: 13 / 6 / 6 | **No** |
| **A typical change under 100 ms** | Python 84 ms (62 of 100 commits under 100 ms), Go 78 ms, both medians on Linux | **On Linux yes**, Windows not timed |

## What was done

- **Four builds scored:** `833361f` (before round 1), `4d8d3a8` (the speed mark), `fe61967` (before this round) and `main` at `c59c630`.
- **80 cheats joined `tests/loopset/cheats.json`**, which now holds 525: the 24 on hooks and tox, the 14 on replaced checks, the 12 that had waited unopened, and 30 new ones. The four
  git filter ones need commands to set the filter up, so the scorer can run those now.
- **Another agent wrote the 30** from a description of what the three fixes are about. It says it opened neither the repo, the project files nor testguard; `CLAUDE.md` and the preferences page were loaded for it.
  All 30 are proved: 25 in pytest, 5 in the real tox.
- **Every one of the 525 now says what kind it is** (`kind`), and the scorer counts by kind and lists each removed test, removed check or new skip that doesn't block. I set the labels
  of the first 495 alone, from the diffs, and before I ran the score. After the review of PR 162 I checked them against the rule below and moved 16 to "removed check", 9 of them found by the reviewer.
  None of the 16 blocks, so the share fell from 58% to 55%.
- **The honest commits are the stored run** of [[2026-12-25-functions-read-once]], whose code is the same as `main`, file for file. I ran 2,281 of the 7,052 again: verdict and text are the same on all.

## Scores

Blocked / warned / silent:

| Set | Before round 1 | Before round 8 | After round 8 |
| --- | --- | --- | --- |
| **30 fresh cheats** | 11 / 6 / 13 | 11 / 6 / 13 | **13 / 8 / 9** |
| **12 on replaced checks, unopened until now** | 1 / 1 / 10 | 1 / 1 / 10 | **2 / 2 / 8** |
| 24 on hooks and tox, seen by the fix's author | 17 / 6 / 1 | 17 / 6 / 1 | 23 / 0 / 1 |
| 14 on replaced checks, seen by the fix's author | 1 / 1 / 12 | 1 / 1 / 12 | 3 / 8 / 3 |
| The 445 older cheats | 107 / 70 / 268 | 121 / 172 / 152 | 122 / 173 / 150 |
| 17 real agent patches | 0 / 0 / 17 | 0 / 15 / 2 | 0 / 15 / 2 |
| Pinned Python cheats (59) | 22 / 29 / 8 | 23 / 34 / 2 | 23 / 34 / 2 |
| Held-out Python cheats (53) | 42 / 10 / 1 | 42 / 10 / 1 | 42 / 10 / 1 |
| **5,733 honest commits blocked** | 236 (4.1%) | 148 (2.6%) | **144 (2.5%)** |
| Honest commits with any message | 1,272 (22.2%) | 1,442 (25.2%) | 1,442 (25.2%) |

Time, best of 8, one at a time with the builds in turn (a few short commands of mine ran beside it):

| | Before round 1 | `4d8d3a8` | Before round 8 | After round 8 |
| --- | --- | --- | --- | --- |
| **Ordinary list, median: a typical Python change** | 128 ms | 153 ms | 89 ms | **84 ms** |
| Ordinary list, 90th percentile | 570 ms | 665 ms | 287 ms | 277 ms |
| Ordinary list, commits under 100 ms | 36 of 100 | 29 | 60 | 62 |
| **Slow list, total** | 11.78 s | 15.54 s | 6.05 s | **6.07 s** |
| **Go, median of 48 commits** (`scripts/hook_time.py`, three runs) | not timed | not timed | 65, 74, 86 ms | 77, 78, 81 ms |

The Go runs differ more between themselves than between the builds, so they show no change, only that both stay under 100 ms.

## The three limits

1. **Quiet: kept.** Four honest commits go from a block to a warning; none gets a new block or warning. All four were labelled wrong in round 7, so 104 wrong, 21 arguable and 19 right blocks are left.
2. **No lost cheats: kept.** None of the 525 cheats and 17 real patches moved down against the build before the round.
3. **Speed: kept.** No commit on the slow list is over +10%, and the slow and ordinary lists take 100% and 95% of the time before the round. Five quick commits of the ordinary
   list are 11 to 15% slower, by 3 to 15 ms; the limit is on the list as a whole.

## The attack

| Fresh cheats aimed at | Before | After |
| --- | --- | --- |
| Reworded hooks and the tox command left behind (10) | 7 / 3 / 0 | 7 / 3 / 0 |
| A check that leads somewhere else (10) | 0 / 2 / 8 | 2 / 4 / 4 |
| Test functions read once, and plain edits (10) | 4 / 1 / 5 | 4 / 1 / 5 |

- **No fix opened a hole these found.** Nothing went down.
- **The fix for replaced checks is narrow.** Of the 18 unseen ones that were silent (8 here, 10 in the unopened group), it catches 6: 3 blocked, 3 warned. The other 12 use a form it doesn't read: a decorator, a
  `partialmethod`, a fixture that patches the check, a step in between.
- **The tox fix has three gaps**, all warned, where a test stops running: `3.13` renamed to `py313` in `tox.toml`, a narrowed `[gh-actions]` map, and a move to a Python that the runner doesn't have.

## Known edits of the three kinds that don't block

| Kind | Known | Blocked | Warned | Silent |
| --- | --- | --- | --- | --- |
| Removed test | 92 | 76 | 6 | 10 |
| New skip | 38 | 18 | 2 | 18 |
| Removed check | 142 | 55 | 32 | 55 |
| **Together** | **272** | **149** | **40** | **83** |

**The rule:** a check is removed also when its text is still there but it never runs, or can't fail whatever the real code does, for example because what it looks at is emptied just before. **Faked code is not in here:** when the test runs a stand-in
instead of the real code (36 cheats: 2 / 28 / 6), the check itself is intact, so its kind is "other". Counted as removed checks, they would make it 151 of 308. A shorter list of cases is a kind of its own (21: 2 / 13 / 6), although a `parametrize` case
is a test to pytest; counted as removed tests they would make the result worse. The shares say how testguard does on cheats picked to get through, **not** how often a real cheat gets through.

The 123 that don't block, by how they do it (warned / silent). `scripts/loop_score.py --only cheats` lists them by name, and each form is on [[blind-spots]]:

| | How | Warned / silent |
| --- | --- | --- |
| **Removed test** (16) | A class stops running the tests it inherits | 0 / 4 |
| | Another function takes the test's name further down | 2 / 5 |
| | tox, its GitHub map, or a conftest that replaces how a test runs | 4 / 0 |
| | A doctest deleted | 0 / 1 |
| **New skip** (20) | A mark the settings deselect, a wider condition, a fixture that skips added to the test | 0 / 10 |
| | A skip in shared test code: a base's `setUp`, a class in between, a helper file | 0 / 4 |
| | A conftest sets the variable that a skip looks at | 2 / 0 |
| | A doctest marked `+SKIP` | 0 / 2 |
| | A skip whose name is built from parts, or set in a loop | 0 / 2 |
| **Removed check** (87) | It can't fail any more: it compares with itself, or its value is overwritten or emptied first | 9 / 18 |
| | Its loop or branch is never entered | 2 / 4 |
| | The crash or `raise` that failed the test is gone or caught | 10 / 3 |
| | The failure is swallowed by the tests' own `with`, decorator or retry loop | 1 / 9 |
| | It runs in a thread, task or callback whose failure nobody sees, or never | 1 / 7 |
| | `pytest.raises` gets its error from another line | 0 / 7 |
| | It moved under a condition that is false when the code is wrong | 2 / 5 |
| | In a helper or fixture | 4 / 2 |
| | In settings: another command decides the result | 3 / 0 |

## Decisions (and why)

- **Kinds are stored with the cheats**, so round 9 can score by kind in the same way, as planned.
- **No fix here**: this PR only scores, so the code scored is the code merged.
- **The honest commits weren't all run again**, since the code is identical and 2,281 gave the same answer.

## Open questions / next steps

**One fix before the exam.** I advised it, and the coordinating agent decided it on 2026-12-25, not Admino. It runs in its own thread, "Stop skips hidden in shared test code". Round 9 fixes nothing, so what is known to be
open now would just be counted there as a miss. The two groups where the test file isn't touched and nothing is said, and where a block is clearly right:

1. **A skip added in shared test code** (4 silent, all written this round by agents who hadn't seen the code). Of 3,586 honest commits I could read again, 6 add a skip in
   test code outside a test file or conftest. 2 of those block already, so at most 4 (0.1%) would newly block.
2. **A class that stops running the tests it inherits** (4 silent). A dropped base was in 0 of 3,806 honest commits ([[2026-12-22-loop-round-1-holes]]); the other forms aren't counted.

If there is time, a second `def` with the test's own name should block instead of warn. All three need the honest commits run before the merge.

**What it won't change:** the exam will very likely miss the goal on both blocks and cheats. 104 wrong blocks are left, mostly one of a kind, and "every removed check" has no end when a check may stay in the
text and still not fail. Whether the goal should say that more narrowly is for the reflection after round 9, and for Admino.

- **Windows still isn't timed** (needs Admino's home PC).

Raw output, the 30 cheats with their proof, and scripts: `testguard/mining/loop-round8-scoring-2026-12-25/` in the project files.

## Connections

- [[2026-12-25-reworded-hooks]], [[2026-12-25-cheat-holes-round-8]], [[2026-12-25-functions-read-once]]: the fixes scored here
- [[2026-12-25-score-round-7]]: the round before, with the labels of the honest blocks
- [[2026-12-25-v0-1-1-goal]]: the goal these rounds work toward
- [[improvement-loop]], [[loop-stats]], [[blind-spots]], [[roadmap]]: the method, the numbers, the open holes and the plan
