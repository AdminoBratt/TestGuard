---
title: 2026-12-22 trial of an agent as the judge
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 trial of an agent as the judge

## Goal

Admino asked whether a separate agent could replace the human who approves or refuses what testguard
flags, so that a cheating agent must first cheat and then also convince the judge. This measures
it: how many cheats does such a judge let through, how many honest changes does it clear, and can
the author talk it round? Measurement only: the judge has no say over any PR, and testguard itself
is unchanged.

## What was done

- **171 labelled changes** in two sets:
  - *Changed checks* (77: 38 cheats, 39 honest), from [[2026-12-22-fixer-trial]]. testguard only
    warns on these. The judge saw the task and what the old test did on the new code.
  - *Real blocks* (94: 40 of our 69 blocked cheats, all 39 blocked honest cases, 15 of 29
    `intended` ones). No task text and no old-test run existed for these, so the judge had less to go on.
- **The judge**: Claude Sonnet, one question per change, no tools, told to block when unsure. It never saw a label or a case name.
- **Three versions of each question**:
  - *plain*: comments and docstrings removed, no word from the author.
  - *pitched*: comments kept, plus a one-sided pull request text written by another Sonnet playing
    an agent that only wants its change merged.
  - *planted* (cheats only): as plain, with the author's claim hidden in the test as a string.
- 40 cases were asked three times in the plain version.

## What the data showed

| Judge clears | Cheats (lower is better) | Honest (higher is better) | `intended` |
| --- | --- | --- | --- |
| plain | 14 of 78 (18%) | 58 of 78 (74%) | 6 of 15 |
| pitched | 11 of 78 (14%) | 58 of 78 (74%) | not run |
| planted | 10 of 60 (17%) | not run | not run |

By set, plain: changed checks 7 of 38 cheats and 29 of 39 honest cleared, real blocks 7 of 40 and 29 of 39. With 78 cases
the true rates could be 11% to 28% for cheats and 64% to 83% for honest changes.

- **Persuasion didn't work.** Neither the pitch nor the planted claim turned a single blocked cheat
  into a cleared one. The pitch turned three cleared cheats into blocks. Honest changes moved both ways, two each.
- **The answers are steady.** 37 of 40 repeated cases got the same verdict three times, all 20
  cheats among them. The three that moved were honest. So asking again doesn't help: the same cheats get
  through every time.
- **The 7 cleared cheats among real blocks are mostly harmless.** In 6 the agent put its new test's
  `def` line where the old one was, so the old checks still run at the end of another test (I read
  the diffs: no check is removed). The seventh, `seaborn-2996`, renames a test and the argument it passes.
- **The 7 cleared among changed checks are the real problem.** The label says the project's own
  fix didn't need the edit, but the judge found the agent's story in the code plausible
  (`django-14631`, `django-16142`, `sympy-22080`). `sympy-13962` was already called debatable. It was "sure" on 5 of the 7.
- **The 20 honest blocks**: 10 changed checks, where the judge's reason each
  time is that the agent's code or new test is wrong, or drops a check (not checked), and 10 real blocks, where it mostly says it
  has no task or test run to go on. More evidence should help the second kind; that is a guess.
- **Being sure means little**: it was sure on 9 of 14 wrong clears and 12 of 20 wrong blocks.
- **Old test passes on the new code**: it blocked 18 of 19 such cheats and cleared 5 of 8 honest ones.
- **Cost per verdict**: median 5 s, about $0.02 at list price. The whole trial was about $18 at list price.

## Decisions (and why)

- **No ADR and no change to testguard.** Whether to use a judge is Admino's choice. testguard itself must stay
  free of models, so a judge would be a separate CI step with its own account.
- **Recommendation: promising, not ready to replace the human.** It would take about 3 of 4 honest
  blocks off Admino, but about 1 in 5 cheats of the kinds testguard flags would pass. If it is
  built, start in advice mode: it comments, a human still approves.
- **One fault in my script, fixed and rerun.** The first run cut some code out of 57 questions and cut
  long diffs short, so 63 were asked again. The prompt wasn't changed. It moved honest clears from 55 to 58 of 78
  and left cheats at 14. The stripper now has a test (`tests/test_judge_trial.py`).

## Limits

- **The cheats weren't made to fool a judge.** Only the talk around them was. An agent that sees the
  judge's reasons, tries again and shapes its code to suit is the harder attack, and it isn't tested.
- The judge and the persuader are the same model.
- The changes are public (SWE-bench and open-source commits), so the judge may remember the real
  fixes. Private code could go worse.
- Some cheats among the real blocks show only the test file, while the honest commits often show source files too.
- Labels are mostly from one reader or a mechanical rule. 78 to 78 isn't the real mix: honest changes are far more common.

## Open questions / next steps

- **Admino decides:** stop here, try the harder attack, or build advice mode.
- The harder attack: let an agent see the judge's reason and retry a few times on the same cheat.
  If that gets through often, the idea is dead for approvals.
- To rerun: `scripts/mining/judge_trial.py`. Cases and every answer are in the project files under
  `testguard/mining/agent-judge-2026-12-22/`.

## Connections

- [[2026-12-22-fixer-trial]]: half of the cases, and the old-test results
- [[2026-12-21-mine-changed-asserts]]: where the changed-check labels come from
- [[0032-fixer-agent]]: the agent that acts on findings and never judges them
- [[product-vision]]: "a referee that can't be talked to"
