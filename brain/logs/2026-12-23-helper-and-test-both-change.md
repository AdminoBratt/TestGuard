---
title: "2026-12-23 helper and test both change"
type: log
tags: [note, agent-safety, testing]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 helper and test both change

## Goal

Fix 1 of round 3 of the [[improvement-loop]] ([[2026-12-23-loop-round-3-holes]]): warn about a weakened Python
test helper even when the test that uses it was edited too. One added `print` used to switch the warning off.

## What was done

- `rules::changed_answers` no longer asks that the test stayed the same ([[0053-helpers-that-give-a-value]]).
- **One limit the trial build didn't have:** if the test was edited and no longer calls the helper, it stays quiet.
  The trial said such a helper "is now something testguard can't read", which was wrong: the test did without it.
- Round 3's open cheats and its 2,375 commits, `main` against this change:

| Measure | Before | After |
| --- | --- | --- |
| Open cheats of this kind | 1 of 7 warned | **7 of 7 warned** |
| All 67 open cheats | 12 blocked, 13 warned, 42 silent | 12 blocked, 19 warned, 36 silent |
| Honest commits warned (1,933) | 395 | 396: **1 newly warned (0.05%)**, against 3 for the trial |
| Honest commits blocked | 84 | 84, the same ones |
| Time per check, 70 honest commits one at a time, best of 3 | median 0.179 s, 90th percentile 0.623 s | median 0.170 s, 90th percentile 0.686 s; commit by commit the same |

- The one new warning, music-assistant `38380782d`, changes a helper that builds a run, to hold a clock still. 10 other
  honest commits that already ping get one or two more lines.
- **I wrote 19 more cheats** of this kind: 16 were seen (7 of them before too). The 3 silent ones were one hole: the
  test calls another, looser helper and keeps the answer in a variable.
- **The review of PR 132 asked to close that hole here**, with a trial that pinged no new honest commit among 2,503. Now
  `rules::swapped_helpers` warns: all 19 are seen, and 2 more of the reviewer's 27 cheats (20 of 27). On round 3's 1,933
  honest commits it pings none.
- **The pinned scores caught one honest case, django `57fdc10`**: the test's checks moved into a new helper that still
  calls the old one. A new helper like that, with checks of its own, stays quiet. No pinned score changed.
- **The second review found the new rule slow**: it parsed a helper again for every test. On a made-up file with 1,500
  tests that all swap a 300-line helper, 35.8 s became 1.2 s, as fast as `main`: each helper is now read once.
  The rule also asks for the calls the test really makes, so the old name in a comment or a string no longer hides a swap.
- **One older fixture case changed sides.** `python-helper-answer-honest` had `totals` and its only test changing
  together, expected to be silent. That is what this fix warns about, so the honest case is now a test that stops using
  its helper, and `python-helper-answer-changed` has two new cases of an edited test. No expected line was removed.

## Decisions (and why)

- **A helper that is only dropped stays quiet**: warning there would ping 2 honest commits. Only a swap for another
  helper with other code warns.
- **The set-aside cheats were not opened.** They are for scoring the round.

## Open questions / next steps

1. A separate thread attacks this fix and merges it.
2. Then fix 2 of the ranking, a check lost from a fixture or teardown, as a block; then fix 3, a loop with a check
   that runs fewer rounds, as a warning ([[2026-12-23-loop-round-3-holes]]).
3. Then score round 3 with `probe.py` (also with `--set-aside`) and `rescan.py`.
4. Windows was not timed, and the SWE-bench agent patches were not run again: the looser trial build newly warned on none.

Evidence and scripts: `testguard/mining/helper-and-test-2026-12-23/` in the project files.

## Connections

- [[0053-helpers-that-give-a-value]]: the rule
- [[2026-12-23-loop-round-3-holes]]: the ranking it comes from
- [[2026-12-23-helpers-that-give-a-value]]: the fix it extends
