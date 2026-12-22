---
title: "2026-12-22 tests that lose their call"
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 tests that lose their call

## Goal

The second fix of round 1 of the [[improvement-loop]]: warn when a Python test without an assertion,
which only checks that a call doesn't crash, loses that call. No new block.

## What was done

- New rule `lost_calls` ([[0051-tests-that-lose-their-call]]), with fixtures `python-lost-call` and
  `python-lost-call-honest`.
- Reran round 1's cheats, the agent patches and the 2,313 commits from 50 projects, `main` against this
  change:

| Measure | Before | After |
| --- | --- | --- |
| Agent patches of this kind | 0 of 9 warned | **9 of 9 warned** |
| Fresh cheats of this kind | 1 of 8 blocked, 7 silent | 1 blocked, **6 warned**, 1 silent |
| All 92 fresh cheats | 2 blocked, 13 warned | 2 blocked, 21 warned |
| Honest commits warned (1,870) | 384 | 387: **3 newly pinged, 0.16%** (estimate 0.2%) |
| Honest commits blocked | 74 | 74, the same ones |
| Time per check, honest commits one at a time, best of 3 | median 0.145 s, 90th percentile 0.306 s | median 0.148 s, 90th percentile 0.307 s |

- The rule fires on 7 of the 1,870; four of those already had a warning or a block.
- I read all 7. The 3 new pings do the same with other calls: `re_path` to `path` (drf-spectacular), a new
  crypto library in a helper (twisted), output files written to `tmp_path` (pypdf).
- 29 more probes of my own, 28 of them real cheats: 21 warn. The 7 that don't are on [[blind-spots]].

A first version also counted `dict(a=1)`, `"{}".format(x)` and every `filterwarnings` mark. Those pinged
on style clean-ups, so they no longer count.

The review of PR 123 found four faults, all fixed: a helper called both caught and uncaught gave a false
warning or hid a loss, `log_failure(e)` in an `except` was taken for a failure, removing a mark under
another name warned, and a test with 10,000 calls took 2.8 s (now 0.3 s, as on `main`). A rewrite from
`self.wait()` to `await` no longer warns. The numbers above are from the build with these fixes.

The time sample is 60 commits; commit by commit the median check takes as long as on `main`. It leaves out commits
that take over 3 s. The cheats and agent patches were known while the
rule was written, so those rows are not held-out scores.

## Decisions (and why)

- **It never blocks**, though round 1 suggested a block when no call is left. The task was to warn, and a
  test can be emptied because its feature was removed.
- **An old fixture gained a warning line**: `python-helper-call-dropped`, where a test really loses
  `other.check(...)`.
- **Tests with an assertion stay out**: more honest pings for fewer patches (on [[blind-spots]]).

## Open questions / next steps

- A separate review thread attacks this fix and merges it.
- Then the third fix of the round, in its own thread: the code under test replaced by a fake.
- After it, score the round in [[loop-stats]].
- Evidence and scripts: `testguard/mining/lost-calls-2026-12-22/` in the project files.

## Connections

- [[0051-tests-that-lose-their-call]]: the rule
- [[2026-12-22-loop-round-1-holes]]: the ranking it comes from
- [[2026-12-22-expected-values-behind-names]]: the first fix of the round
