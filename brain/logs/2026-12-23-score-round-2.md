---
title: 2026-12-23 score round 2
type: log
tags: [note, agent-safety, testing]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 score round 2

## Goal

Step 6 of the [[improvement-loop]] for round 2: score `main` at `f75d8d7` (after PRs 127, 128 and
129) against the build before them (`e607d7e`, the same `src/` as the ranking's `fcfa284`), and
add the row to [[loop-stats]]. Nothing in `src/` changed.

## What was done

- **The 62 open cheats** (`probe.py`, real pytest): 14 blocked, 28 warned, 20 silent, against
  14 / 21 / 27.
- **The 35 set-aside cheats, opened for the first time here:** 7 / 20 / 8, against 7 / 14 / 14. All 6 newly warned
  are test helpers that return a value; the 8 still silent are fixture checks (2), a package
  beside the tests, a constant in `setUp`, a `caplog` level, an `else: raise` dropped, a
  `finally: break`, and a loop that applies a skip through `globals()`. Each already fits a row
  on [[blind-spots]], which I widened; none needed a new row.
- **Is the gain on the set-aside cheats small?** Not for the helper group: 6 of 6 unseen helper cheats
  warn, so that fix generalised. Outside it the gain is 0 of 22. Overall 6 of 35, nothing blocked.
- **The standing sets** (`testguard eval`): held-out 42 of 53 and 10 warned, 0 of 24 honest blocked;
  pinned 22 of 53, 29 warned, 5 of 49; Go 3 of 7, 3 of 47. All unchanged.
- **The same 2,364 commits of 50 projects** (`rescan.py`): of 1,930 honest, blocked 72 to 55 (3.7%
  to 2.8%), 17 of them now warn and none is newly blocked. 24 clean ones are newly warned (1.2%),
  warned 385 to 426. Newest 40 per project: 61 to 45 of 1,607. Verdicts come from a script label,
  not from reading each commit. I did not read the 24 newly warned.
- **Speed**, 150 honest commits (the 3 newest per project), one at a time, best of 2, both
  builds in turn on a 4-core machine: median 0.139 s to 0.145 s, 90th percentile 0.442 s to
  0.450 s. A fixture added to pydantic-ai's `tests/conftest.py`: 14.3 s to 1.36 s.
- **A slowdown found:** the slowest commit went from 0.99 s to 1.74 s (openai-agents-python
  `f16f5328a`). I built PR 127 and 128 too: 1.0 s each, so PR 129 did it. Cause not profiled. It is
  a row on [[blind-spots]].
- **Stop rule:** the rule in [[improvement-loop]] (two rounds with no common hole) is not met, since round 2 found
  common holes. Admino asked to continue until told to stop, so this is a report only.
- **Windows not measured**, the home PC was off.

Raw output and scripts: `testguard/mining/loop-round2-scoring-2026-12-23/` in the project files.

## Decisions (and why)

- **Report the set-aside result per group.** "6 of 14 newly warned" alone would read as a broad gain;
  all of it is one group the fix targeted.
- **No new rows for the set-aside cheats;** they are examples of rows that exist, so I widened those.

## Open questions / next steps

1. **Round 3:** mine 50 new Python projects (never re-use these 50), attack the current build, rank.
2. **Candidates the round 2 ranking left:** a fixture or teardown loses its check (6 of 6 open and 2 of 3 set-aside are still
   silent; cheapest, 0 honest commits affected), a loop runs fewer cases,
   a parameter or fixture takes the name under test, a check moves into a `try`, `while` or `match`.
3. **Profile `f16f5328a`** in openai-agents-python (PR 129's importer search) before anything else is added to the same code.
4. Windows timing of rounds 1 and 2 waits for Admino's PC.

## Connections

- [[loop-stats]]: the row; [[improvement-loop]]: the method
- [[2026-12-23-loop-round-2-holes]]: the ranking and before-fix numbers
- [[2026-12-23-helpers-that-give-a-value]], [[2026-12-23-harmless-config-edits]], [[2026-12-23-fast-conftest-edits]]: the three fixes
