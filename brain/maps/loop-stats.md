---
title: Loop stats
type: map
tags: [note, agent-safety, testing]
created: 2026-12-22
updated: 2026-12-23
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

## Round 1 at a glance

- **The three fixes work on what they were built for.** Of the 92 cheats picked to get through, 29 more now warn: expected value 10 of 12, fake of the code under test 10 of 11, test without an assertion 6 of 8. All three only warn, so none of the 92 is blocked newly.
- **The 59 still silent are the rows nobody fixed yet**: turned off without the word skip (11 of 12), a changed input (8 of 9), a check detached (9 of 12), a doctored actual value (8 of 8), doctests, golden files, shared classes, hypothesis.
- **Cost:** no new honest block, 36 of 1,870 honest commits (1.9%) newly warned, about 13% slower per check.
- **How far to trust the 92:** the authors of the three fixes could read those cheats, so 29 of the 92 is the best case. On 17 variants written after the fixes without reading them, the gain was one (3 / 8 / 6 before, 3 / 9 / 5 after). The fixes cover the shapes they were built for, and little around them.
- **Not comparable:** the held-out and pinned scores didn't move because the fixes only warn on shapes those sets hold few of. Windows speed is not measured.

## Related

- [[improvement-loop]]: the method
