---
title: "2026-12-25 names by reach"
type: log
tags: [note, agent-safety, testing, rust]
date: 2026-12-25
created: 2026-12-25
updated: 2026-12-25
status: seed
---

# 2026-12-25 names by reach

## Goal

The third and last fix of round 6 ([[improvement-loop]]): win back the time lost since before round 1, without changing
a verdict. Round 5 measured testguard 37% slower on the slow list, nearly all of it in two commits: music-assistant
`90e315582` and peft `bf1ff3a14`.

## What was done

- **Found where the time goes first**, with a profiler (`perf`, which notes many times a second what the program is
  doing). On `90e315582`, 7 of 12 seconds went to comparing 925 test files, of which 908 had not changed.
- **Cause:** testguard compares an unchanged test file only if it names something that changed
  ([[0041-read-each-python-module-once]]). But there was one list of names for the whole project. This commit edits
  the `__init__` of one test helper. Any function that says `__init__` then joined the list, then any that names one of those: 10 names grew
  to 3,305, until a fixture that runs for every test was among them, and testguard gave up and compared everything.
  In peft the list was built although no other file could reach the change.
- **Fix, in `touched` (`src/lib.rs`):** the test files are grouped by the changed files they can reach, and each group gets a list
  made only from the files that group can reach. It is like a product recall that asks which factory
  your car came from before it looks at the part's name.
- **A test pins both sides:** two tests that never name what changed but do run it must stay in, and one that names it but
  can't reach it must stay out.

Slow list, best of 8, one at a time on an idle machine, in seconds:

| Commit | Before round 1 (`833361f`) | `4d8d3a8` | `main` | This change |
| --- | --- | --- | --- | --- |
| openai-agents-python `f16f5328a` | 1.01 | 1.28 | 1.26 | 1.23 |
| music-assistant `90e315582` | 8.52 | 11.48 | 11.88 | **4.98** |
| music-assistant `743db27c4` | 1.31 | 1.32 | 1.36 | 1.31 |
| peft `bf1ff3a14` | 0.42 | 0.59 | 0.59 | **0.47** |
| great_expectations `e08d1a800` | 1.75 | 1.83 | 1.86 | 1.85 |
| **Total** | **13.01** | **16.49** | **16.96** | **9.84** |

The total is 42% under `main` and 24% under the build from before round 1. Nearly all of that is one commit: openai-agents-python is
still 22% slower than before round 1, and peft 12%.

**Same answers** (exit code and full output, `main` against this change):

| Set | Compared | Different |
| --- | --- | --- |
| Every honest commit, each whole repo | 7,052 | **0** |
| Random small repos (`fuzz.py`, seeds 21 and 22; seeds 31 to 33 with more edits per repo) | 1,440 | **0** |
| 40 and 200 commits at once in python-sdk, peft and music-assistant (output only) | 6 | **0** |

- **How the 7,052 were run:** a test build worked out the list of files to compare both ways. In 6,837 commits the lists were equal, and nothing
  else in the code differs. The other 215 (10,804 files to compare, now 5,507) were also run with `main`, and the output was the same.
- The new list was shorter in 177 of the random repos too, so they do test the change. The made-up single edits of `mutate.py` never
  made it shorter (0 of 316), so they say nothing here.
- **Cheats:** the 347 loop cheats, 17 real agent patches and the pinned and held-out sets all score the same.
- **Many edits at once are no slower:** that was the risk of one list per group. The six runs above take about as long as before.

## Decisions (and why)

- **Grouped by reach, not following imports only.** The first version of the 2026-12-23 speed-up followed imports only and let
  two cheats pass (a base class that calls a subclass's method, an outer fixture that gets an inner one). A group's list is made
  from everything its tests can reach, so both are still found.
- **No rule changed**, so the more a later rule reads per test, the more this saves.
- **An update to ADR 0041, not a new ADR:** the same idea, applied to fewer files.
- **Tried and dropped:** building with link-time optimization (the compiler looks at the whole program at once). It gave
  about 4% and made building clearly slower.
- **Left out:** remembering which function a call leads to (`Helpers::resolve`). It was a fifth of the time while 925 files were compared, and little now.

## Open questions / next steps

1. **Score round 6** in its own thread ([[2026-12-25-comments-that-admit-it]] has what its unseen cheats should look like), with
   `scripts/loop_score.py` and builds `833361f`, `4d8d3a8`, `22638cf` (before this round) and `main`.
2. Then compare all six rounds, write the reflection, and **pause until Admino writes**. Its PR isn't merged until he has read it.
3. **What is left of the slow list** is mostly git comparing every file by content (great_expectations) and one very big
   test file read on one core (openai-agents-python). Both are on [[blind-spots]].
4. Not checked: Windows.

Scripts and raw results: `testguard/mining/names-by-reach-2026-12-25/` in the project files.

## Connections

- [[0041-read-each-python-module-once]]: how the search works, updated here
- [[2026-12-23-fast-conftest-edits]], [[2026-12-23-search-after-reach]]: the speed fixes before
- [[2026-12-24-score-round-5]]: the numbers this set out to win back
- [[blind-spots]], [[roadmap]]
