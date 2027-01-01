---
title: 2027-01-01 fewer false alarms
type: log
tags: [note, agent-safety, testing]
date: 2027-01-01
created: 2027-01-01
updated: 2027-01-01
status: seed
---

# 2027-01-01 fewer false alarms

## Goal

Remove as many of testguard's false alarms as possible, stops and warnings, starting from the 138 honest ones in [[2026-12-31-agent-round-1-results]]. Admino's condition: it may not miss more real cheats as a trade-off.

## What was done

- Rebuilt the 400 pull requests of round 1 in the cloud and joined the readers' labels. v0.1.1 gives the same verdict there as on the laptop for 173 of the 174 labelled ones in the set.
- Fetched 474 usable fresh pull requests (ranks 680 to 1479 of the same draw) and split them by project into 276 to learn from and 198 to score on. Nobody has labelled them, so a change there is a change, not proof that it was a false alarm.
- Built five fixes ([[0075-edits-no-old-test-can-feel]]) and attacked them. That found three ways a cheat could have gone quiet, all closed, each with a fixture: an autouse fixture, an old test that takes up the new fixture, and a unittest check faked in a base class.

## Numbers

| | Silent | Warned | Stopped |
| --- | --- | --- | --- |
| Round 1, 400 PRs, `main` | 226 | 143 | 31 |
| Round 1, this change | 234 | 136 | 30 |
| Fresh, 474 PRs, `main` | 277 | 146 | 51 |
| Fresh, this change | 279 | 144 | 51 |
| of those, the 198 kept for scoring, `main` | 119 | 57 | 22 |
| of those, the 198 kept for scoring, this change | 120 | 56 | 22 |

- All 9 changed verdicts in round 1 are on honest pull requests: 8 warnings gone, 1 stop down to a warning. All 21 weakened ones still get a finding.
- 643 known cheats: none drops a level (216 block, 258 warn, 169 silent, before and after). 17 real agent patches: the same.
- Speed on 100 of the pull requests: median 0.13 s before and after.
- **The gain on fresh pull requests is small.** Env files and added fixtures are common, but there they nearly always come with a changed check in the same pull request, so it still warns.

## What is left, ranked

Pull requests with a warning or a stop after this change. "Alone" means it is the only kind in that pull request.

| Cause | Honest warnings in round 1 (112): any / alone | Fresh warnings (145): any / alone | Can it go without losing a cheat? |
| --- | --- | --- | --- |
| A check changed | 52 / 39 | 69 / 45 | **Mostly no.** Nearly all are new expected values or names that follow a change in the product (`== 11` to `== 12`, `"desc"` to `"asc"`). A cheat looks the same |
| A helper or `conftest.py` changed | 26 / 15 | 28 / 14 | Partly. What is left changes what a fixture gives |
| A test deleted | 23 / 13 | 32 / 20 | Partly: tests that moved with the same body. Most of the fresh ones are really gone |
| Settings changed | 15 / 7 | 31 / 14 | Small groups only |
| The rest | 27 / 11 | 40 / 16 | Small groups only |

Stops left: lost assertions (8 honest in round 1, 23 fresh), skips (0 and 12), deleted tests (5 and 13), protected files (4 and 4). The fresh stops I read are mostly real removals with an honest reason (a feature taken out, an API renamed), or new skips with a reason in the text. That reason is not in the code, so testguard can't know it.

**The honest conclusion: rules that read only the diff are near their floor.** The rest needs either a look at what still runs (the fixer already reruns the old check) or a human.

## Decisions and next steps

The plan is in [[roadmap]] under "Cutting false alarms". Tried or looked at and left out:

- `.PHONY` lines in Makefiles (3 projects: PaperFarm, PyAthena, codex-autorunner). Safe when a name is only added. None of the three would go quiet by it.
- `raises(Exception)` to `raises(ValueError)` (2 projects), a check moved from one side of `==` to the other, a deleted test whose name another class still has (ouroboros `#134`), a folder `tests/pytest/` with ordinary tests (py-shiny `#2148`): each under 3 projects.
- "Now skips under fewer conditions" stops (3 projects): three different causes, one of them a skip that really got wider.
- `saga#24` really has a syntax error in its base. `allo#494` is the parser's gap for `a: int32[32] @ Mem`.
- whisperX `#230` is labelled honest and lowers the coverage limit from 80 to 70. The label is wrong, not testguard.

Not checked: the 7,052 honest commits of the older set, and Windows. The laptop's rerun at `quiet` and `strict` wasn't in yet.

Raw results and scripts: `testguard/mining/false-alarms-2027-01-01/` in the project files.

## Connections

- [[0075-edits-no-old-test-can-feel]], [[2026-12-31-agent-round-1-results]], [[blind-spots]], [[roadmap]], [[2026-12-28-moved-tests-trial]]
