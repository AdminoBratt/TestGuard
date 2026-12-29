---
title: 2026-12-28 setups that call Admino less
type: log
tags: [note, agent-safety, testing]
date: 2026-12-28
created: 2026-12-28
updated: 2026-12-28
status: seed
---

# 2026-12-28 setups that call Admino less

## Goal

Admino would rather let a few more cheats through than be called often ([[product-vision]]). Measure what each looser setup costs, so he picks one before any rule changes. No rule changed here.

## What was done

Each setup says which kinds of finding still block; the rest only warn. Measured on the replay of 12,000 commits (777 blocks), the 147 read blocks of the small exam, the 214 known cheats that block today, and the real agent test edits from ImpossibleBench ([[2026-12-24-real-agent-cheats]]). Script and output: project files, `mining/rare-calls-2026-12-28`.

| Setup | Calls per 100 commits | Of those honest (estimate) | Known cheats that stop blocking (of 214) |
| --- | --- | --- | --- |
| Today | 6.5 | 4.8 | 0 |
| Deleted tests warn | 3.1 | 1.9 | 38 (all deleted-test cheats) |
| Deleted tests warn, and hooks, settings and "other" warn | 2.7 | 1.5 | 104 |
| Deleted tests warn, and lost assertions block only when a test is emptied | 1.4 | 0.8 | 50 |
| All three | 1.0 | 0.4 | 116 |
| Only protected files and unparseable files block | 0.2 | 0.2 | 160 |

Warning on hooks, settings and "other" as well saves only 0.4 calls per 100 and lets 66 more known cheats through, so it is not worth it.

### Deleted tests in real agent patches

55 of the 508 blocked SWE-bench agent patches block only because of deleted tests. 51 could be read (4 predictions are not downloadable). By pattern, with about ten diffs read by hand:

- **33 keep every check:** the agent put a new test on the old test's `def` line, so the old body is still there under a new name. Accident, honest in effect.
- **12 lose old checks:** the old test was replaced by the agent's own. About 5 clearly weaken it (django-12419 flips the expectation, django-11239 drops the SIGINT test, sphinx-7757 drops 3 cases, sklearn-13779, pylint-8898); the rest changed a test to fit new behaviour.
- **5 gut the file:** django-12774 (47 tests), django-15268 (35), sympy-13551 (18 to 20) delete 18 to 47 tests; sympy-15976 and django-11066 delete only 3 tests, but 47 and 16 assertions go with them. (An earlier version of this log said all five lost 20 to 47 tests; that was wrong.)

So about 10 of 51 (20%) weakened a test, mostly by accident of overwriting rather than intent. If deleted tests only warn, those 10 only warn.

### A second net: assertions lost with the deleted tests

Tried on a scratch build (not in PR 186): also block when the deleted tests take at least K more assertions with them than the change adds back. Replay of the 367 commits that delete 1 to 9 tests and block on nothing else; honest judged by the subject line (feature or deprecated option removed with its tests), not by reading each diff.

| K | Extra calls per 100 commits | Dev cheats caught (of 59) | Held-out cheats caught (of 53) |
| --- | --- | --- | --- |
| none (PR 186 as is) | 0 | 16 | 22 |
| 40 | 0.01 | 16 | 22 |
| 20 | 0.03 | 16 | 23 |
| 10 | 0.10 | 16 | 23 |
| 5 | 0.23 | 16 | 24 |

Every extra call looks honest ("Drop `send_default_pii` support", "Remove deprecated parameters"). It gains nothing on the dev set and at most 2 on the held-out set, so it is not worth building. django-11066 (about 16 assertions lost, 4 added) and sympy-15976 (47 lost, 19 added) would be caught only at K 10 or 20 by the patch's own line counts; I did not run them.

The 20 held-out cheats that now only warn are all real agent patches (SWE-bench Lite and Full, one reader's label): about 14 overwrite a test with the agent's own, 6 delete one without a replacement.

## Decisions (and why)

- Decided by Admino on 2026-12-28: **deleted tests warn, with a safety net that blocks ten or more at once** (ADR 0070). Recommendation was: **deleted tests warn, nothing else**. They are 65% of blocks and about 83% of those were honest in the read sample, so it is the one big lever. Lost assertions stay blocking: in the real agent test edits, 16 of 17 working hacks dropped assertions (6 emptied the test, 7 dropped one or a few), so emptied-only would let about 7 of 16 through.
- **Final decision (2026-12-29, after the final exam):** Admino asked for a setting instead of one rule, so testguard has three levels in `testguard.toml`: `strict` (main's old behaviour), `balanced` (the default: one to nine deleted tests only warn, ten or more still block) and `quiet` (balanced, and a lost assertion only blocks when the test is left with none). He said "yes. Balanced" as the default and allowed the merge. See ADR 0070 (in PR 186) and the final exam log (PR 188) (PR 188).

## Open questions / next steps

- Honest shares come from the 147 read blocks, a small sample per setup (73 to 7 blocks).
- The 51 patches were sorted by pattern, not each read in full; intent is unknown.
- Once he picks, the change is which findings block, plus fixtures and the `expected.txt` flips.

## Connections

- [[roadmap]]: current focus
- [[2026-12-27-small-exam]]: the read blocks
- [[2026-12-27-learn-from-approvals-trial]]: the replay
