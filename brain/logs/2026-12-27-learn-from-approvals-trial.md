---
title: 2026-12-27 learn from repeated approvals, replay trial
type: log
tags: [note, agent-safety, testing]
date: 2026-12-27
created: 2026-12-27
updated: 2026-12-27
status: seed
---

# 2026-12-27 learn from repeated approvals, replay trial

## Goal

Find out whether the idea is worth building before the release: after a person has approved the same kind of block several times in a project, testguard asks once, "Should I only warn about this from now on?", and a yes becomes a visible setting in that project. Deleted tests and new skips are never offered. This is a trial on real history, not the feature. It serves the "no wrong blocks" part of [[product-vision]] ([[2026-12-25-v0-1-1-goal]]).

## What was done

- **Build:** `main` at `1386b51` (PRs 165 to 172 included).
- **History:** the newest 600 non-merge commits (fewer in a few projects) of **20 projects no earlier round used**, oldest first, 12,000 in all (list in the mining folder). `testguard check <sha>^` ran on each. None of the 20 was tuned on; they are named in no log, dataset or the exam.
- **Pretend:** every block is approved by a human (a best case: nobody has to be careful). The setting switches on at the Nth approval of the same kind and acts from the next commit on. A block is saved if every finding in it is of a kind that is switched on.
- **Two meanings of "the same kind":** *narrow* is the same rule on the same file (for instance "settings changed in `tox.ini`"); *wide* is the same rule anywhere in the project (for instance "lost assertions"). Never offered: deleted tests and new skips, as Admino said; and a stricter variant that also never offers lost assertions.
- **Cheats let in:** the 214 of 585 known cheats that block (round 9 build) were checked against the kinds that switched on anywhere in the replay. This is an upper bound: it assumes the project where the setting is on is also the one the cheat lands in. Narrow kinds were matched by file name.

## Result

777 of 12,000 commits block (6.5%). 502 of them are deleted tests and 83 are new skips, which are never offered, so **three quarters of all blocks (585 of 777) can never be saved**.

| Meaning of "same kind" | Never offered | Threshold | Projects asked (of 20) | Questions | Blocks saved (of 777) |
| --- | --- | --- | --- | --- | --- |
| narrow | deleted, skips | 3 / 5 / 10 | 12 / 4 / 1 | 28 / 6 / 1 | 23 / 8 / 2 |
| wide | deleted, skips | 3 / 5 / 10 | 19 / 16 / 8 | 29 / 22 / 10 | 128 / 106 / 68 |
| wide | deleted, skips, lost assertions | 3 / 5 / 10 | 7 / 6 / 2 | 11 / 8 / 2 | 23 / 16 / 4 |

- **Many projects never reach the threshold with a kind that is safe to offer.** At 5 approvals, a narrow kind is reached in only 4 of 20 projects. Even counting every kind, the never-offered ones included, only 9 of 20 get there.
- **The wide version saves real calls but through the wrong door.** Nearly all of its 106 saved blocks are *lost assertions*, which is the kind a cheat looks like. Turn lost assertions off the list and 16 of 777 are saved (2%), with 8 questions.
- **Cheats let in.** With the wide meaning at 5, lost assertions, hooks and CI-file edits switch on somewhere, and **89 of the 214 blocking cheats would only warn** there (62 without lost assertions). With the narrow meaning 24 would, nearly all by file name `conftest.py`, which is where a cheat goes. I did not read the 777 blocks one by one, so a cheat among them that a person would approve by mistake is not counted.
- **Asking early costs more than it saves.** At 3, narrow asks 28 questions to save 23 blocks, fewer than one block per question.

## Decisions (and why)

- **Dropped (Admino, 2026-12-27).** Learning from repeated approvals is not built, for the reasons below. It was not on the roadmap, so nothing was removed there. The replay data stays in the project files (`mining/learn-from-approvals-2026-12-27`) for the next trial, on deleted tests that were removed together with the code they tested.
- **Recommendation: don't build it before the release, and probably not as proposed.** Whatever is safe to offer is rare (2% of blocks, 4 of 20 projects reach 5), and whatever saves much is the very kind that hides cheats. The wrong blocks that cost people time are being cut at the source instead (settings edits, plugin hooks, [[0065-unclear-settings-edits-warn]], [[0067-own-plugin-hooks-warn]]).
- **What would change it:** real approval counts from the first users after release (does the approval store show repeated approvals of the same file?). Then a visible list of approvals is the cheap first step, and the offer can be tried on settings files only, where the narrow version saves 8 blocks per 12,000 commits at 5 approvals.

## Open questions / next steps

- Nothing: the idea is dropped. The replay also shows testguard blocked about 6 to 7 in 100 commits, three quarters of them deleted tests or new skips, so the next lever is telling a test deleted together with its code from a cheat.
- Not tested: how people answer the question (clicking yes by habit is the real risk), and whether blocks on commits like these are wrong or right; all were counted as approved.

## Connections

- [[project-hub]]: where the current focus is kept
- [[2026-12-27-score-round-9]]: the 585 cheats and the exam whose cheat verdicts were reused
- [[blind-spots]]: unchanged, the trial found none
