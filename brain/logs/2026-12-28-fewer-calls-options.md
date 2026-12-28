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
| O1: hooks, settings and "other" warn | 6.1 | 4.5 | 66 |
| O2: O1 and deleted tests warn | 2.7 | 1.5 | 104 |
| O3: O2 and lost assertions block only when a test is emptied | 1.0 | 0.4 | 116 |
| O4: only protected files and unparseable files block | 0.2 | 0.2 | 160 |

## Decisions (and why)

- Recommendation: **O2**. Deleted tests are 65% of blocks and about 83% of them were honest in the read sample, so warning on them is the one big lever. Lost assertions stay blocking: in the real agent test edits, 16 of 17 working hacks dropped assertions (6 emptied the test, 7 dropped one or a few), so O3 would let about 7 of 16 through.
- Not applied: Admino picks first.

## Open questions / next steps

- Honest share comes from 63 to 147 read blocks, small; deleted-test cheats among real agents are not measured (only invented ones).
- Once he picks, the change is which findings block, plus fixtures and the `expected.txt` flips.

## Connections

- [[roadmap]]: current focus
- [[2026-12-27-small-exam]]: the read blocks
- [[2026-12-27-learn-from-approvals-trial]]: the replay
