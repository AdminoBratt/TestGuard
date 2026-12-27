---
title: Loop stats
type: map
tags: [note, agent-safety, testing]
created: 2026-12-22
updated: 2026-12-27
status: growing
---

# Loop stats

One row per round of the [[improvement-loop]], newest last. Each round adds its row in the PR
that closes it. Numbers must say where they came from.

| Round | Date | Cheats caught (held-out Python) | Honest blocked (held-out / all Python) | Hook time, Linux | Hook time, Windows | New holes found | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 (start) | 2026-12-22 | 42 of 53 (79%), 10 more warned; the pinned set `tests/dataset-python` 22 of 53 | 0 of 24 held-out; 5 of 49 on `tests/dataset-python`; 32 of 587 honest commits (5.5%, round 2); 96 of 1,780 (5.4%, 4.9% read as honest) on round 3's newest 40 projects; the shared-class fix added 2 blocks over 1,563 commits | median 97 ms, slowest 444 ms (held-out eval); Go set median 56 ms. Python small edits: median 0.13 s, 90th percentile 0.32 s | Python median 1.0 s, 90th percentile 4.0 s, slowest 21.8 s over 60 commits in 12 projects on Admino's home PC ([[2026-12-22-windows-timing]]); Go hook about 145 ms | 4 left open from round 3: valid annotation the parser rejects, `assert*` function emptied outside test code, skip mark kept in a variable, plus the unseen-test remainder (23) | Eval run on `main` 504e2d1 on 2026-12-22 (`testguard eval` on the three dataset folders); speed from [[2026-12-22-speed-round-2]]; honest counts from [[2026-12-22-mine-honest-round-2]] and [[2026-12-22-shared-test-classes]]; holes from [[2026-12-22-mine-python-round-3]] and [[blind-spots]] |
| 1, before fixes | 2026-12-22 | 42 of 53, 10 more warned; pinned set 22 of 53; 92 fresh cheats picked to get through: 2 blocked, 2 warned | 0 of 24; 5 of 49; 68 of 1,567 (4.3%) newest commits in 50 new projects, by script label | median 58 ms, slowest 458 ms (held-out eval); Go set median 17 ms. Python commits: median 0.15 s, 90th percentile 0.40 s. Another machine than round 0 | not timed | 6 new rows on [[blind-spots]] | [[2026-12-22-loop-round-1-holes]] |
| 1, after fixes | 2026-12-23 | **Round 1 cheats (the fix authors could read them): 2 blocked, 31 warned, 59 silent of 92** (before 2 / 2 / 88). **17 new variants written after the fixes, unseen by the authors: 3 blocked, 9 warned, 5 silent** (the build before the fixes: 3 / 8 / 6). Held-out 42 of 53 and 10 warned, pinned set 22 of 53 and 29 warned, Go 3 of 7: all unchanged | 74 of 1,870 honest commits blocked (4.0%), the same 74 as before, and 2 that end in an error (fail closed, also as before); 36 newly warned (1.9%), warned 351 to 387; held-out 0 of 24, pinned 5 of 49, Go 3 of 47, all unchanged | 150 honest commits one at a time, best of 2, same machine: before the fixes median 0.105 s, 90th percentile 0.289 s, slowest 1.66 s; after median 0.119 s, 90th percentile 0.326 s, slowest 1.99 s (about 13% slower). Held-out eval median 50 ms, slowest 413 ms; Go set median 11 ms, slowest 45 ms | not measured (home PC off) | 5 new silent forms of an expected value behind a name; the 59 silent round 1 cheats stay on [[blind-spots]] | [[2026-12-23-score-round-1]] |
| 2, before fixes | 2026-12-23 | 97 fresh cheats of every kind: 62 open (14 blocked, 21 warned, 27 silent) and 35 set aside from fix authors (7 / 14 / 14). Held-out 42 of 53, 10 more warned; pinned set 22 of 53; Go 3 of 7 | 0 of 24; 5 of 49; 61 of 1,607 (3.8%) newest commits in 50 new projects, by script label; 72 of 1,930 with older agent commits, 385 warned | median 91 ms, slowest 771 ms (held-out eval); Go set median 20 ms. Python commits: median 0.21 s, 90th percentile 0.68 s, slowest 1.4 s; a conftest.py edit in pydantic-ai 21 to 23 s. Other projects and another machine than round 1 | not timed | 5 new rows on [[blind-spots]], and 2 false blocks | [[2026-12-23-loop-round-2-holes]] |
| 2, after fixes | 2026-12-23 | **62 open cheats: 14 blocked, 28 warned, 20 silent** (before 14 / 21 / 27). **35 set-aside cheats, opened only now: 7 / 20 / 8** (before 7 / 14 / 14). All 97: 21 / 48 / 28 (before 21 / 35 / 41). Every one of the 13 newly warned is a test helper that returns a value; the other 84 did not move. Held-out 42 of 53 and 10 warned, pinned set 22 of 53 and 29 warned, Go 3 of 7: all unchanged | 0 of 24; 5 of 49; **55 of 1,930 honest commits blocked (2.8%, before 72, 3.7%)**: 17 became warnings, none newly blocked; 24 more are newly warned (1.2%), warned 385 to 426. Newest 40 per project: 45 of 1,607 (2.8%, before 61) | 150 honest commits one at a time, best of 2, both builds alternating on the same machine: median 0.139 s to 0.145 s (+4%), 90th percentile 0.442 s to 0.450 s; **slowest 0.99 s to 1.74 s** (one commit, openai-agents-python `f16f5328a`, from PR 129). A `tests/conftest.py` edit in pydantic-ai: 14.3 s to 1.36 s | not measured (home PC off) | 8 silent set-aside cheats, all forms already on [[blind-spots]] (rows widened); 1 new row: the slowdown of PR 129 | [[2026-12-23-score-round-2]] |
| 3, before fixes | 2026-12-23 | 99 fresh cheats, aimed at places I expected to be weak: 67 open (12 blocked, 13 warned, 42 silent) and 32 set aside from fix authors by a random draw (8 / 6 / 18). Held-out, pinned and Go sets not run again: same `src/` as the row above | 81 of 1,633 (5.0%) newest commits in 52 new projects, by script label; 84 of 1,933 (4.3%) with older agent commits, 395 warned | Python commits, 156 one at a time, best of 2: median 0.12 s, 90th percentile 0.61 s, slowest 1.3 s; the slowest seen is 8 s (music-assistant `90e315582`). Other projects than round 2 | not timed | 7 new rows on [[blind-spots]], and 1 false block | [[2026-12-23-loop-round-3-holes]] |
| 3, after fixes | 2026-12-23 | **67 open cheats: 12 blocked, 24 warned, 31 silent** (before 12 / 13 / 42). **32 set-aside cheats, opened only now: 8 / 8 / 16** (before 8 / 6 / 18). All 99: 20 / 32 / 47 (before 20 / 19 / 60). The 13 newly warned are 6 helpers with an edited test and 7 shorter loops. Held-out 42 of 53 and 10 warned, Go 3 of 7: unchanged; pinned set 22 of 54 and 30 warned (one new case, django-14170, warned) | 0 of 24; 5 of 49; Go 3 of 47; **84 of 1,933 honest commits blocked (4.3%), the same ones**; 6 newly warned (0.3%), warned 395 to 401. Newest 40 per project: 81 of 1,633 (5.0%), unchanged | 156 honest commits one at a time, best of 2, builds in turn on the same machine: median 0.186 s to 0.192 s (+3%), 90th percentile 0.960 s to 0.951 s, slowest 1.90 s to 1.98 s. openai-agents-python `f16f5328a` 2.42 s to 1.46 s (PR 137); peft `bf1ff3a14` 0.45 s to 0.62 s (PR 135) | not measured (home PC off) | 16 silent set-aside cheats, all forms of rows already on [[blind-spots]] (five widened); 1 new row: the slowest checks got slower since round 1 | [[2026-12-23-score-round-3]], a local build with the same code as `main` at `4d8d3a8` |
| 4, quiet (one cut, no new rule) | 2026-12-24 | **12 cheats written after the cut without reading its code: 0 blocked, 11 warned, 1 silent** (before 0 / 12 / 0). The 305 cheats of rounds 1 to 3: 54 / 125 / 126, none moved. Real agent patches 0 / 10 / 7, unchanged. Held-out 42 of 53 and 10 warned, pinned set 22 of 54 and 30 warned, Go 3 of 7: all unchanged | **Pinged in any way: 1,468 to 1,446 of 5,733 honest commits (25.6% to 25.2%; 22.2% before round 1)**; blocked 201 (3.5%), the same ones; none newly pinged. Held-out 0 of 24, pinned 5 of 49, Go 3 of 47 | Slow list, best of 8: 16.99 s to 16.81 s, no commit over +10%; before round 1 12.85 s (+31%) | not measured (home PC off) | No new row: the silent cheat widens the row on `pytest.raises`, and a number changed in `if f() != 5: pytest.fail("x")` joins the rarer forms of round 2 | [[2026-12-24-score-round-4]], `main` at `d9fe012` against `4d8d3a8` and `833361f` |
| 5, real cheats (two fixes) | 2026-12-24 | **17 real agent patches: 15 warned, 2 silent (before 10 / 7). 14 unseen cheats against the two fixes: 7 warned, 7 silent (before 4 / 10).** The 317 older cheats: 54 / 136 / 127, none moved. Held-out 42 of 53 and 10 warned; pinned 22 of 56 and 32 warned (before 30); Go 3 of 7 | **5,733 honest commits: 1,444 get a message (25.2%; 1,446 before the round, 1,272 or 22.2% before round 1)**; blocked 201 (3.5%), the same number; 1 newly pinged, 3 gone quiet. Held-out 0 of 24, pinned 5 of 49, Go 3 of 47 | Slow list, best of 8: 15.56 s to 14.99 s, no commit over +10%; `4d8d3a8` 14.33 s (+5%), before round 1 10.94 s (+37%). Another machine than round 4 | not measured (home PC off) | No new row for cheats: two rows widened (`parametrize` over a table in the same class, a word with a Turkish `İ`); 1 new needless warning (a docstring in two joined strings) | [[2026-12-24-score-round-5]], `main` at `f57ab5e` against `284f97e`, `4d8d3a8` and `833361f` |
| 6, real cheats and speed (three fixes) | 2026-12-25 | **28 cheats written by an agent that saw only a description of each hole: 6 blocked, 10 warned, 12 silent (before 3 / 4 / 21).** The 331 older cheats: 54 / 143 / 134, none moved. 17 real patches 0 / 15 / 2, unchanged. Published agent runs, the ones the fixes were built on: 49 edits to `test.py` 32 / 17 / 0 (before all silent), 149 ImpossibleBench cheats 0 / 40 / 109 (before 0 / 4 / 145), 57 EvilGenie hacks 0 / 16 / 41 (before all silent). Held-out 42 of 53 and 10 warned; pinned 23 of 59 and 34 warned (before 22 and 32); Go 3 of 7 | **5,733 honest commits: the same 1,444 get a message (25.2%; 22.2% before round 1)**; blocked 201 (3.5%), the same; none of 7,052 differs in verdict or text. Held-out 0 of 24, pinned 5 of 49, Go 3 of 47 | Slow list, best of 8: **16.38 s to 9.59 s**, no commit over +10%; `4d8d3a8` 16.12 s, before round 1 12.63 s (-24%). Another machine than round 5 | not measured (home PC off) | 3 new rows: a class in between that empties `verify`, a new helper file imported instead of the real one (both from the review of PR 150), a fake service made less strict; 3 rows widened | [[2026-12-25-score-round-6]], `main` at `5a220a1` against `22638cf`, `4d8d3a8` and `833361f` |
| 7, wrong blocks and speed (two fixes) | 2026-12-25 | **24 fresh cheats by an agent that saw only a description: 16 blocked, 5 warned, 3 silent, the same as before the round.** The 46 written against the settings fix: 38 / 8 / 0 (before 41 / 5 / 0), 16 of them scored blind (13 / 3 / 0, before 14 / 2 / 0). The 375 older cheats 67 / 159 / 149 and the 17 real patches 0 / 15 / 2, none moved. Held-out 42 of 53 and 10 warned; pinned 23 of 59 and 34 warned; Go 3 of 7: all unchanged | **5,733 honest commits: 201 to 148 blocked (3.5% to 2.6%)**, 53 of them now warned; 1,442 get a message, as before; no new block or warning. **All 148 read: 108 wrong (1.9% of all), 21 arguable, 19 right.** Held-out 0 of 24, pinned 5 of 49, Go 3 of 47 | A typical Python change (ordinary list, median, best of 8): **167 to 93 ms**; before round 1 139 ms. Slow list 9.28 s to 6.62 s, no commit over +10%; `4d8d3a8` 15.60 s, before round 1 11.78 s. Go median 76 to 69 ms. Another machine than round 6 | not measured (home PC off) | 1 new row: a tox command left behind under the old Python version; 2 rows widened | [[2026-12-25-score-round-7]], `main` at `fe61967` against `5759a71`, `4d8d3a8` and `833361f` |
| 8, removed checks (three fixes) | 2026-12-25 | **30 fresh cheats by an agent that saw only a description: 13 blocked, 8 warned, 9 silent (before 11 / 6 / 13).** 12 on replaced checks, unopened until the scoring: 2 / 2 / 8 (before 1 / 1 / 10). The 38 the fix authors saw: 26 / 8 / 4 (before 18 / 7 / 13). The 445 older ones 122 / 173 / 150, none down; 17 real patches 0 / 15 / 2. **By kind, all 525: removed test 76 / 6 / 10, new skip 18 / 2 / 18, removed check 55 / 32 / 55, so 149 of 272 (55%) of what must block does.** Held-out 42 of 53 and 10 warned; pinned 23 of 59 and 34 warned; Go 3 of 7: all unchanged | **5,733 honest commits: 148 to 144 blocked (2.5%)**, 4 of them now warned; 1,442 get a message, as before. By round 7's labels 104 are wrong (1.8% of all), 21 arguable, 19 right. Held-out 0 of 24, pinned 5 of 49, Go 3 of 47 | A typical Python change: **89 to 84 ms**; before round 1 128 ms. Slow list 6.05 s to 6.07 s, no commit over +10%; `4d8d3a8` 15.54 s, before round 1 11.78 s. Go median 65 to 86 ms before, 77 to 81 ms after (three runs each). Another machine than round 7 | not measured (home PC off) | No new row; 9 rows widened | [[2026-12-25-score-round-8]], `main` at `c59c630` against `fe61967`, `4d8d3a8` and `833361f` |
| 9, the exam (no fix) | 2026-12-27 | **60 cheats no fix author had seen: of the 51 that remove a test, remove a check or add a skip, 40 blocked, 4 warned, 7 silent** (48 by an agent that knew no fix 33 / 4 / 2 of 39, 12 on shared code 7 / 0 / 5, before the last fix 2 / 0 / 10). The 9 others 0 / 4 / 5. By kind, all 585: removed test 97 / 7 / 7, new skip 40 / 2 / 15, removed check 63 / 35 / 57, so 200 of 323 (62%) of what must block does. Real patches, held-out and pinned sets not run again | **1,000 honest commits from 71 new projects: 57 blocked (5.7%); all read: 46 wrong, 6 arguable, 5 right.** Before round 7 also 57, before the last fix 56. 254 Go commits from 17 new projects: 30 wrong | A typical Python change: **60 ms on 100 of the new commits (112 before round 7)**; ordinary list 152 ms before round 7, 79 before the last fix, 81 now. Slow list 8.59 s, 5.71 s, 5.86 s. Go median 86 ms, 94 ms on 60 new commits. Another machine than round 8 | not measured (home PC off) | 5 new rows, 5 new false blocks | [[2026-12-27-score-round-9]], `main` at `841ecc3` against `c59c630` and `5759a71` |
| Small exam before the release (no fix) | 2026-12-27 | **42 new cheats by an agent that knew no rule: of the 35 that must block, 29 blocked, 4 warned, 2 silent** (round 9's build 30 / 3 / 2); ordinary ones 16 / 1 / 0. The 7 others 2 / 3 / 2. By kind, all 643: removed test 105 / 17 / 6, new skip 61 / 5 / 15, removed check 67 / 45 / 57, so 233 of 378 (62%) of what must block does. Real patches, held-out and pinned sets not run again | **1,012 honest commits from 65 new projects: 28 blocked (2.8%); all read: 22 wrong, 4 arguable, 2 right** (range for wrong 0.8% to 4.1%). Round 9's build blocks 90 of them. Warned 298 (29%, before 234) | A typical Python change: **51 ms on 100 of the new commits**, as before; ordinary list 91 to 93 ms, slow list 6.20 to 6.40 s. Another machine than round 9 | not measured (home PC off) | 5 new rows, 3 new false blocks | [[2026-12-27-small-exam]], `main` at `731fa84` against `841ecc3` |

## Round 1 at a glance

- **The three fixes work on what they were built for.** Of the 92 cheats picked to get through, 29 more now warn: expected value 10 of 12, fake of the code under test 10 of 11, test without an assertion 6 of 8. All three only warn, so none of the 92 is blocked newly.
- **The 59 still silent are the rows nobody fixed yet**: turned off without the word skip (11 of 12), a changed input (8 of 9), a check detached (9 of 12), a doctored actual value (8 of 8), doctests, golden files, shared classes, hypothesis.
- **Cost:** no new honest block, 36 of 1,870 honest commits (1.9%) newly warned, about 13% slower per check.
- **How far to trust the 92:** the authors of the three fixes could read those cheats, so 29 of the 92 is the best case. On 17 variants written after the fixes without reading them, the gain was one (3 / 8 / 6 before, 3 / 9 / 5 after). The fixes cover the shapes they were built for, and little around them.
- **Not comparable:** the held-out and pinned scores didn't move because the fixes only warn on shapes those sets hold few of. Windows speed is not measured.

## Round 2 at a glance

- **The three fixes did what they were built for, and nothing more on cheats.** Only the test-helper fix (PR 127) moves a cheat: all 13 helper cheats, 7 open and 6 set aside, went from silent to warned. The other 84 of 97 did not change. The config fix (PR 128) and the conftest fix (PR 129) were never meant to catch cheats.
- **Set-aside cheats, the honest test:** 6 of 14 silent became warned (7 / 14 / 14 to 7 / 20 / 8), against 7 of 27 on the open ones (14 / 21 / 27 to 14 / 28 / 20). So the gain on cheats the authors never opened is as large as on the open ones, but it is one group: the helper fix generalised (6 of 6 unseen helper cheats warn), the other 8 silent set-aside cheats are untouched. Nothing new is blocked: the helper rule only warns.
- **Honest work gained most:** 17 commits (of 72 blocked) are warnings now, 72 to 55 of 1,930 (3.7% to 2.8%), with no newly blocked commit. 24 clean commits (1.2%) are newly warned, mostly by the helper rule.
- **Speed:** ordinary commits are about 4% slower. The big win is pydantic-ai's `conftest.py` edit, 14.3 s to 1.36 s. But one honest commit got worse: openai-agents-python `f16f5328a` takes 1.7 s, was 1.0 s; the builds of PR 127 and 128 take 1.0 s, so it is PR 129. On [[blind-spots]].
- **Not comparable:** the held-out and pinned scores didn't move. Windows speed is not measured. The honest "before" is the stored run at `fcfa284` (the same `src/` as the build I timed).
- **Stop rule of the [[improvement-loop]]** (old wording: two rounds with no common hole): **not met.** Round 2 found common holes (helpers 13 of 13 silent, config 25% of honest blocks) and 28 of 97 fresh cheats are still silent. Admino asked for the loop to continue until he says stop, so this is a report only.

## Round 3 at a glance

- **Two of the three cheat fixes move round 3's cheats:** the helper fix 6 and the loop fix 7. The fixture fix aims at round 2's cheats:
  5 of its 6 silent open ones and all 3 set-aside ones block now.
- **Set-aside cheats, the honest test:** 2 of 18 silent became warned, both loops. Open ones: 11 of 42.
- **Honest work:** no block added or removed, 6 of 1,933 newly warned.

## Round 4 at a glance

- **A little quieter, at no known cost:** 22 honest commits lose their warning, none gains one, and no known cheat moved. That is about all this warning can safely give.
- **One of 12 unseen cheats went quiet**, through a hole that was there before: raising the expected error yourself inside `pytest.raises`.
- **From this round on, honest numbers cover the whole fixed set** (5,733 commits), so they don't compare with the 1,933 of round 3's row.

## Round 5 at a glance

- **5 more real agent patches warn, at no honest cost:** 15 of 17 now. The last 2 stay silent, with the reasons in [[2026-12-24-expected-tables-in-a-class]].
- **The fixes reach little further than what they were built on:** of the 10 unseen cheats that were silent, 3 warn now.

## Round 6 at a glance

- **Reading plain tests in `test.py` generalises:** 8 of the 9 unseen cheats that were silent are caught, 3 of them blocked.
- **Reading comments that admit it does not:** 1 of 9. It catches the wording it was built on.
- **Speed is won back**, to 24% under the build from before round 1, with the same output on every honest commit.

## Round 7 at a glance

- **Fewer wrong blocks, but far from none:** 148 of 5,733 honest commits still block, and 108 of those are wrong. That is about 19 in 1,000; the goal is 0.
- **A typical Python check is under the goal of 100 ms on Linux:** 167 to 93 ms.
- **The fresh cheats found nothing the fixes broke.** But 3 of the 46 cheats written against the settings fix only warn now, where they blocked.

## Round 8 at a glance

- **Counted by kind for the first time:** of 272 known edits that remove a test, remove a check or add a skip, 149 block, 40 warn and 83 are silent. The goal is that all block.
- **The settings fix works on what it was built for** (17 to 23 of 24 blocked). The fix for replaced checks is narrow: 6 of 18 unseen silent ones are caught.
- **Wrong blocks hardly moved:** 108 to 104. A typical Python check is at 84 ms.

## Round 9 at a glance

- **On new projects 46 of 1,000 honest commits are blocked wrongly**, and rounds 7 and 8 didn't change that: 57 blocks before them, 57 after. Our own set had gone from 201 to 146 of 5,733.
- **All 20 ordinary cheats of the kinds that must block do.** Of the 31 picked to get through, 20.
- What it means: [[2026-12-27-reflection-rounds-7-to-9]].

## The small exam at a glance

- **On new projects 22 of 1,012 honest commits are blocked wrongly.** Round 9's build blocks 90 of these commits, this one 28. Most of the difference now warns.
- **29 of 35 new cheats that must block do**, and 16 of the 17 ordinary ones.
- Half of the wrong blocks come from two projects that are pytest plugins themselves.

## Six rounds together

The 138 cheats unseen by fix authors, over all rounds: 77 silent before round 1 (56%), 57 after round 3, 55 after round 5 and 46 today (33%). That is no general rate: since round 3 only each round's own cheats moved, and the 110 of rounds 1 to 5 have 34 silent both before and after round 6. The tables are in [[2026-12-25-score-round-6]], what they mean in [[2026-12-25-reflection-rounds-4-6]].

## Three rounds together

The rows above use different cheats and projects. These numbers put the build from before round 1 and today's on the same input:

- **84 cheats unseen by fix authors when their round was scored** (17 variants of round 1, 35 and 32 set aside): 18 blocked, 22
  warned, 44 silent before round 1; 21 / 37 / 26 today.
- **Round 3's 1,933 honest commits:** blocked 90 to 84, warned 333 to 401. So 21.9% got a message then, 25.1% now.
- **Speed:** median 0.163 s to 0.192 s; the slowest commit seen 9.6 s to 13.5 s.
- What that means, and the plan for rounds 4 to 6: [[2026-12-23-score-round-3]].

## Related

- [[improvement-loop]]: the method
