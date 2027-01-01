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
- Built five fixes and attacked them myself. That found three holes. Then the review of PR 208 ran 15 cheats with pytest, red before and green after: `main` warns on all 15, and 13 went fully silent. I closed those and four more of my own, and measured again. The safe forms cleared 3 of 874 pull requests, so three fixes came out again ([[0075-same-code-is-no-edit]]).

## Numbers

| | Silent | Warned | Stopped |
| --- | --- | --- | --- |
| Round 1, 400 PRs, `main` | 226 | 143 | 31 |
| First version, with holes | 234 | 136 | 30 |
| Holes closed | 230 | 140 | 30 |
| What ships | 227 | 143 | 30 |
| Fresh, 474 PRs, `main` | 277 | 146 | 51 |
| First version, with holes | 279 | 144 | 51 |
| Holes closed | 277 | 146 | 51 |
| What ships | 277 | 146 | 51 |

- The 643 known cheats and 17 real agent patches: none drops a level. **They didn't in the first version either**, so that set alone doesn't show that a quieter rule is safe. Attacks on the new rule do.
- The 21 weakened pull requests of round 1 all still get a finding.
- The fresh pull requests were read only in the half meant for it. Both halves were scored more than once, so they aren't fresh for a next round: draw new ones.

Unseen: this only removes alarms, so the cheats are the ones already known: all 643 stay at their level (216 blocked, 258 warned, 169 silent), and so do the reviewer's 15 and my 13 written against the first version. On 474 fresh agent PRs (ranks 680 to 1479) no verdict changes and nothing new is flagged. Tuned on: the 400 PRs of round 1. ([[rule-promotion]])

## What is left, ranked

Counted on the first version, so a few pull requests lower than what ships. "Alone" means it is the only kind in that pull request.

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

Raw results and scripts: `testguard/mining/false-alarms-2027-01-01/` in the project files. `dropped/` has the code and tests that came out, `review-pr208/` the reviewer's cheats. Run both on any new quiet rule.

## Connections

- [[0075-same-code-is-no-edit]], [[rule-promotion]], [[2026-12-31-agent-round-1-results]], [[blind-spots]], [[roadmap]], [[2026-12-28-moved-tests-trial]]
