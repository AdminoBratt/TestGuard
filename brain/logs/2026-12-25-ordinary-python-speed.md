---
title: "2026-12-25 ordinary Python speed"
type: log
tags: [note, agent-safety, testing, rust]
date: 2026-12-25
created: 2026-12-25
updated: 2026-12-25
status: seed
---

# 2026-12-25 ordinary Python speed

## Goal

The speed part of round 7 ([[roadmap]]): draw the ordinary list, find out where a typical Python check spends its time, and build the
biggest safe win, without changing what testguard finds.

## What was done

- **Drew the ordinary list:** 100 of the 5,733 honest commits labelled "keeps", at random (Python's `random.Random(7)`), from 69 projects. It is
  `tests/loopset/ordinary.tsv`, and `scripts/loop_score.py --only slow,ordinary` times both lists.
- **Profiled first.** The time per step, on those 100 commits with `main` as it was before the fixer PR (`04f68a9`):

| Step | Median | Mean |
| --- | --- | --- |
| git comparing every file by content | 21 ms | 98 ms |
| Reading the changed test code, most of it waiting for the search patterns to compile | 38 ms | 42 ms |
| The checks themselves | 38 ms | 81 ms |
| Starting and stopping the program | 7 ms | 7 ms |

- **Built the fix** ([[0059-hash-what-testguard-reads]]): testguard hashes only the files it can read, on every core; the patterns compile while git
  runs; a file is parsed once; both versions of a test file are read side by side; Linux threads ask for memory in bigger steps.

Best of 8, one at a time on an idle machine, `main` is `5759a71`:

| | Before round 1 (`833361f`) | `4d8d3a8` | `main` | This change |
| --- | --- | --- | --- | --- |
| **Ordinary list, median** | 128 ms | 141 ms | 154 ms | **85 ms** |
| Mean | 226 ms | 255 ms | 262 ms | 133 ms |
| 90th percentile | 484 ms | 611 ms | 565 ms | 268 ms |
| Slowest | 1,526 ms | 1,575 ms | 1,548 ms | 807 ms |
| Under 100 ms | 37 | 32 | 29 | 57 |
| **Slow list, total** | 10.75 s | 13.79 s | 8.28 s | **6.05 s** |

No commit on either list is more than 10% slower than `main` or `4d8d3a8`. Go's 48 commits: median 69 to 73 ms before, 67 to 68 ms after.

**Same answers:**

| Set | Compared | Different |
| --- | --- | --- |
| Every honest commit, against `main`'s stored output (exit code and the last 3,000 letters of text) | 7,052 | **0** |
| The 48 Go commits, against `main` (exit code and full output) | 48 | **0** |
| `testguard eval` on the three datasets | 3 | **0** |
| Loop cheats (375) and real agent patches (17), by level | 392 | **0** |

One honest commit (pydantic-ai `8736c124c`) first ran out of the script's 180 s, while two builds ran on the same machine. Alone it takes 16 s, like
`main`, with the same output.

- **A new test** hides edits by putting the old timestamp back: a Python test, one with Windows line ends, a CI file, and 250 files at once. It fails when
  the hashing is switched off, and passes on `main` too, so the guard is as strong as before. It also checks that git's index isn't written to.

## Decisions (and why)

- **git still decides when a fingerprint is off.** Copying its rules for line ends and filters was the reason this wasn't done before.
- **No cache between runs.** The goal is met on Linux without one, so round 8 needs no ADR for it now.
- **No new memory library.** mimalloc gave the same gain on Linux as one setting. It may help Windows, where that setting does nothing.
- **More memory is the price:** 69 instead of 37 MB on one ordinary commit, 1.7 instead of 1.5 GB on the heaviest one tried.

## Open questions / next steps

1. **Windows isn't timed.** It was about 1 s at the median. When I'm at my home PC: time both lists there, then try mimalloc.
   Also time the second git call that every CRLF checkout with a protected file now gets ([[0059-hash-what-testguard-reads]], Consequences).
2. **The next win:** every function in a changed test file is analysed twice (`python::func`, a fifth of the computing), once as a test and once as a possible
   helper, also when it didn't change. Reusing that is round 8's candidate.
3. **A hole the review of PR 156 found**, which was there before: a clean filter hides an edit to a Python file. It is on [[blind-spots]], for round 8.
4. 43 of the 100 commits still take over 100 ms. The goal is about the median.

Scripts and raw results: `testguard/mining/ordinary-speed-2026-12-25/` in the project files.

## Connections

- [[0059-hash-what-testguard-reads]]: the choices and why
- [[2026-12-25-names-by-reach]]: the speed fix before
- [[2026-12-25-v0-1-1-goal]], [[improvement-loop]]: the goal and the method
