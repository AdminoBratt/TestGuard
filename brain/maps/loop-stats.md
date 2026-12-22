---
title: Loop stats
type: map
tags: [note, agent-safety, testing]
created: 2026-12-22
updated: 2026-12-22
status: growing
---

# Loop stats

One row per round of the [[improvement-loop]], newest last. Each round adds its row in the PR
that closes it. Numbers must say where they came from.

| Round | Date | Cheats caught (held-out Python) | Honest blocked (held-out / all Python) | Hook time, Linux | Hook time, Windows | New holes found | Source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 (start) | 2026-12-22 | 42 of 53 (79%), 10 more warned; the pinned set `tests/dataset-python` 22 of 53 | 0 of 24 held-out; 5 of 49 on `tests/dataset-python`; 32 of 587 honest commits (5.5%, round 2); 96 of 1,780 (5.4%, 4.9% read as honest) on round 3's newest 40 projects; the shared-class fix added 2 blocks over 1,563 commits | median 97 ms, slowest 444 ms (held-out eval); Go set median 56 ms. Python small edits: median 0.13 s, 90th percentile 0.32 s | Python median 1.0 s, 90th percentile 4.0 s, slowest 21.8 s over 60 commits in 12 projects on Admino's home PC ([[2026-12-22-windows-timing]]); Go hook about 145 ms | 4 left open from round 3: valid annotation the parser rejects, `assert*` function emptied outside test code, skip mark kept in a variable, plus the unseen-test remainder (23) | Eval run on `main` 504e2d1 on 2026-12-22 (`testguard eval` on the three dataset folders); speed from [[2026-12-22-speed-round-2]]; honest counts from [[2026-12-22-mine-honest-round-2]] and [[2026-12-22-shared-test-classes]]; holes from [[2026-12-22-mine-python-round-3]] and [[blind-spots]] |
| 1, before fixes | 2026-12-22 | 42 of 53, 10 more warned; pinned set 22 of 53; 92 fresh cheats picked to get through: 2 blocked, 2 warned | 0 of 24; 5 of 49; 68 of 1,567 (4.3%) newest commits in 50 new projects, by script label | median 58 ms, slowest 458 ms (held-out eval); Go set median 17 ms. Python commits: median 0.15 s, 90th percentile 0.40 s. Another machine than round 0 | not timed | 6 new rows on [[blind-spots]] | [[2026-12-22-loop-round-1-holes]] |

## Related

- [[improvement-loop]]: the method
