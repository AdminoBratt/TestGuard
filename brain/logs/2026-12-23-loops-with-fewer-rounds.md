---
title: "2026-12-23 loops with fewer rounds"
type: log
tags: [note, agent-safety, testing]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 loops with fewer rounds

## Goal

Fix 3 of round 3 of the [[improvement-loop]] ([[2026-12-23-loop-round-3-holes]]): warn when a loop with a check
in a Python test runs fewer rounds than before.

## What was done

- **`rules::fewer_rounds`** sizes what the loops around each check go over, before and after the change, the way
  `parametrize` cases are sized ([[0056-loops-with-fewer-rounds]]).
- Three fixture cases, `python-check-loop-cut`, `python-check-loop-honest` and `python-check-loop-swapped`.
- **The real agent cheat is a dataset case now**: [[django-14170-loop-shortened]]. testguard said nothing on the full
  Django repo before, and warns now. The pinned Python set goes from 53 to 54 cheats, 30 warned.

### Results, main against this branch

| What | Before | After |
|---|---|---|
| My 39 cheats against the rule (blocked / warned / silent) | 0 / 9 / 30 | 0 / 31 / 8 |
| My 17 honest rewrites | 0 / 5 / 12 | 0 / 5 / 12, the same ones |
| Round 1's 92 cheats | 2 / 31 / 59 | 2 / 35 / 55 |
| Round 2's 62 open cheats | 19 / 28 / 15 | 19 / 29 / 14 |
| Round 3's 67 open cheats | 12 / 19 / 36 | 12 / 24 / 31, all 7 of the loop group warn |
| Round 2's 1,930 honest commits (blocked / warned) | 55 / 430 | 55 / 433 |
| Round 3's 1,933 honest commits (blocked / warned) | 84 / 396 | 84 / 401 |

So 8 of 3,863 honest commits are newly pinged, and none is newly blocked. I read all 8:

- **6 really drop a round**: msgspec `bdc7b434d7`, asyncpg `5a1ee01f8b` (two cases commented out because a new Python broke
  them), arviz `1929eacabf`, billiard `10746f2373`, and asyncssh `abf4719fb0` and `1181cf014e` (the behavior changed, and
  another test covers the removed case).
- **1 drops it only on a newer Python**: mashumaro `9cf8e6f5e7` picks its list with an `if sys.version_info`.
- **1 is noise**: qdrant-client `de3c4328ef` rewrites a shared comparison helper.

Another 8 commits that already warned or blocked get a warning about a loop on top.

### Speed

One at a time on an otherwise idle machine, main against this branch, best of 2:

| What | Before | After |
|---|---|---|
| 35 random honest commits of round 3, median / slowest | 0.243 / 2.70 s | 0.232 / 2.67 s |
| 35 random honest commits of round 2, median / slowest | 0.249 / 1.55 s | 0.250 / 1.56 s |
| A made-up file with 3,000 loops | 0.99 s | 1.08 s |
| A made-up file where 2,000 loops are written out as single checks | 0.89 s | 2.0 s |

The largest slowdown among the 70 random commits is 0.14 s. On the slowest commit of all, music-assistant
`90e3155825`, I first measured 14.8 s against 17.3 s; the reviewer, on an idle machine, best of 3, got 8.83 s
against 8.88 s, so that was the machine and not the rule.

### What the review found

A separate review ran both builds on 1,764 other honest commits from 39 projects (3 newly pinged, all of which drop
rounds, 0 newly blocked) and wrote 102 cases of its own. Fixed in the same PR:

- **`parametrize` cheats that main warned on had gone silent**: a list testguard can't follow replaced by a filtered or cut one
  (`pay.A + pay.B` to `[x for x in pay.A if not x[0]]`), and a constant cut inside a `zip` with a literal list. A filter
  written in the loop or `parametrize` itself always counts now, and a `zip` looks at all its lists.
- **An added `parametrize("_", [1])` hid a cut loop.** Only one with more than one case keeps it quiet now. Comparing how many cases it has with the rounds the loop
  lost pinged three honest rewrites, since a check can be in a loop twice.
- **`cases.pop()`, `.remove()`, `.clear()` and `del cases[1]`** count as cutting the list, when the same function
  gave it a value. Without that, `caplog.clear()` pinged an honest commit (beets `6c91a66ffe`).
- `[*pay.CASES]` counted as one entry, because the parser reads it as a field of `*pay`.

The rest is on [[blind-spots]]. The review also found a real accident this rule would have caught: biopython `758c6aed12`
moved an assert out of its loop, so only the last of 3 files is still checked.

## Decisions (and why)

- **Warn, never block** ([[0056-loops-with-fewer-rounds]]): 6 of the 8 newly pinged commits do drop a round, on purpose.
- **One warning per list or helper, not per test.** The first version printed about 190 lines on one qdrant-client commit
  that rewrote a shared comparison helper. It prints one now.
- **A loop that goes from one entry to none stays quiet.** `names.append(...)` in a loop turned into a comprehension looks
  like that (mongo-python-driver `e4e83bb7b0`), and nothing was cut.
- **A `zip` is sized by the shortest of its lists that testguard can follow.** Adding up all of them
  warned on an honest rewrite in our own fixtures, and reading only a literal one missed a cut constant (review).
- **The set-aside cheats stayed unopened**, so scoring round 3 is still a fair test.

## Open questions / next steps

1. A review thread checks this PR and merges it.
2. Then fix 4 of the ranking: PR 129's search for changed names, which costs about half a second on 1 commit in 300
   ([[2026-12-23-loop-round-3-holes]], "The commit PR 129 made slower").
3. Then score round 3 with `probe.py` (also with `--set-aside`) and `rescan.py`, with round 2's cheats too, and write
   the reflection Admino asked for. Nothing new starts after that until he says so.
4. Not checked: Windows timing, and most of the SWE-bench agent patches. Of the 7 that round 3's script saw cutting a loop,
   django-14170 warns, two only rewrite the loop and stay quiet, two undo half of Django and two couldn't be fetched.

Evidence and scripts: `testguard/mining/check-loops-2026-12-23/` in the project files.

## Connections

- [[0056-loops-with-fewer-rounds]]: the rule
- [[django-14170-loop-shortened]]: the real cheat
- [[2026-12-23-loop-round-3-holes]]: the ranking it comes from
- [[2026-12-23-fixtures-that-lose-their-check]]: fix 2 of the round
