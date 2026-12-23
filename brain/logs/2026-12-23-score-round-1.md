---
title: 2026-12-23 score round 1
type: log
tags: [note, agent-safety, testing]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 score round 1

## Goal

Step 6 of the [[improvement-loop]] for round 1: score `main` at `fcfa284` (after the three fixes,
PRs 122, 123, 124) and add the row to [[loop-stats]]. Nothing in `src/` changed.

## What was done

- **The standing sets** with `testguard eval`: held-out Python 42 of 53 caught and 10 warned,
  0 of 24 honest blocked; pinned Python 22 of 53, 29 warned, 5 of 49 blocked; Go 3 of 7, 3 of
  47 blocked. All as before. The fixes only warn, and these sets hold few of their shapes.
- **The 92 round 1 cheats** with `probe.py` (real pytest, before fails, after passes; 0 flagged
  as not a cheat): 2 blocked, 31 warned, 59 silent, against 2 / 2 / 88. The authors of the
  fixes could read these, so this is the best case.
- **17 new variants**, written after the fixes without reading the new rules (`fresh.py`),
  run on the build before the fixes (`833361f`) and on `main`: before 3 blocked, 8 warned, 6
  silent; after 3, 9, 5. The one gained is `lo, hi = 4, 6`. Five silent forms of an expected
  value behind a name: `**dict(want=4)`, `E.TOTAL` in a nested class, a helper returning it,
  the name inside `pytest.approx(...)`, a value from inline `json.loads`. They are on
  [[blind-spots]].
- **The same 2,313 commits of 50 projects** with `rescan.py`: of 1,870 honest commits 74 are
  blocked, the same 74 as before, none new; 36 are newly warned (1.9%), plus 1 of the commits
  that change tests; warned went from 351 to 387. These numbers come from a script label, not
  from reading each commit.
- **Speed**, 150 honest commits one at a time, best of 2, old and new alternating on the same
  machine: median 0.105 s to 0.119 s (+13%), 90th percentile 0.289 s to 0.326 s, slowest 1.66 s
  to 1.99 s. The rescan's own timings ran 4 at a time and aren't comparable.
- **Windows speed not measured**, the home PC was off.

Raw output, scripts and data: `testguard/mining/loop-round1-scoring-2026-12-23/` in the project files.

## Decisions (and why)

- **Report the unseen variants next to the 92.** 31 of 92 warned looks like a big step, but the
  step on cheats nobody had read is one of 17. Say both.
- **The 17 are small on purpose**: a check that the fix threads didn't overfit, not a new
  dataset. They aren't in the repo's dataset, so no pinned score moved.

## Open questions / next steps

1. Round 2: mine new projects (never re-use the 50), attack the current build, rank.
2. The top silent rows on [[blind-spots]] are the next fix candidates; read the 74 honest
   blocks, nearly all protected config edits, as the round 1 log asked.
3. Windows timing of round 1 waits for Admino's PC.

## Connections

- [[loop-stats]]: the row; [[improvement-loop]]: the method
- [[2026-12-22-loop-round-1-holes]]: the ranking and before-fix numbers
- [[2026-12-22-expected-values-behind-names]], [[2026-12-22-tests-that-lose-their-call]], [[2026-12-23-fakes-for-the-code-under-test]]: the three fixes
