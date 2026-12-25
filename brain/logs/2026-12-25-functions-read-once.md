---
title: "2026-12-25 functions read once"
type: log
tags: [note, agent-safety, testing, rust]
date: 2026-12-25
created: 2026-12-25
updated: 2026-12-25
status: seed
---

# 2026-12-25 functions read once

## Goal

The speed part of round 8 ([[roadmap]]): every function in a changed test file was analysed twice, once as a test and once as a possible
helper. Stop that without changing what testguard finds.

## What was done

- **Measured the most it could give first**, with a build that simply skips the second reading: about 7 to 9% of a typical change.
- **Built it** ([[0059-hash-what-testguard-reads]], the part added today): a test is read once, as a helper, and that result is reused. Where a test and a
  helper differ (a `return` in the middle, a `yield`, a file with an assertion function that checks nothing) it is read again as before. 98% of the test functions
  tried are reused.

Best of 8, one at a time on an idle machine, `main` is `c556d9e`:

| | `main` | This change |
| --- | --- | --- |
| **Ordinary list, median** | 92 ms | **84 ms** |
| Mean | 151 ms | 141 ms |
| 90th percentile | 300 ms | 295 ms |
| Slowest | 1,074 ms | 917 ms |
| Under 100 ms | 56 | 59 |
| **Slow list, total** | 6.65 s | 6.55 s |

One ordinary commit (`37c9f6052`) came out 10% slower, 62 against 56 ms. Timed four more times it was 55 to 58 against 57 to 63, so that was noise. The
build of 2026-12-24 (`4d8d3a8`) wasn't timed again: `main` was already far under it ([[2026-12-25-ordinary-python-speed]]).

**Same answers:**

| Set | Compared | Different |
| --- | --- | --- |
| Every reused function in 12,738 Python files of 69 projects, all fields, against reading it again | 142,770 | **0** |
| Honest commits, verdict and the last 3,000 letters of text | 7,052 | **0** |
| Loop cheats (445) and real agent patches (17), blocked, warned and silent | 462 | **0** down a level, same totals |
| `testguard eval` on the three datasets, scores | 3 | **0** |

- **A new test** covers each case where the reuse would be wrong. Each guard was taken out in turn, and the test failed every time.

## Decisions (and why)

- **The unchanged functions are still read in both versions of a file.** What a function counts as also depends on the rest of its file (its names, its lists), so
  reusing across versions could change a finding. The goal is met on Linux without it.

## Open questions / next steps

1. **Round 8 can be scored now.** The 12 unopened cheats are in `testguard/mining/cheat-holes-round8-2026-12-25/unseen8/B.json` in the project files.
   All honest commits have this build's results in `functions-read-once-2026-12-25/honest-results.jsonl.gz`, which scoring can use if `src/` hasn't changed.
2. **Windows still isn't timed.** When I'm at my home PC: both lists there.
3. 41 of the 100 ordinary commits still take over 100 ms. The goal is about the median.

Scripts and raw results: `testguard/mining/functions-read-once-2026-12-25/` in the project files.

## Connections

- [[0059-hash-what-testguard-reads]]: the choice and why
- [[2026-12-25-ordinary-python-speed]]: the speed part of round 7, which found this
- [[2026-12-25-cheat-holes-round-8]], [[2026-12-25-reworded-hooks]]: the other round 8 fixes
