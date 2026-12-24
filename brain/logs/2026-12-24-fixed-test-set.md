---
title: 2026-12-24 fixed test set
type: log
tags: [note, agent-safety, testing]
date: 2026-12-24
created: 2026-12-24
updated: 2026-12-24
status: seed
---

# 2026-12-24 fixed test set

## Goal

First step of round 4 ([[2026-12-23-score-round-3]], [[improvement-loop]]): gather the cheats, real agent patches and honest commits of
rounds 1 to 3 in one place, with one script that scores any number of builds on all of it. Nothing in `src/` changed, and no rule.

## What was done

- **The set** is in `tests/loopset/`: `cheats.json` (305 cheats: round 1's 92 open and 17 fresh, round 2's 62 open and 35 set-aside, round 3's 67 open and 32
  set-aside), `real/` (the 17 real agent patches that may be kept, with their base commits: the test-file part only, with the projects' licences and a README), and `honest.tsv.gz` (7,052 commits of 152
  projects, the three rounds' lists joined; no commit is in two rounds).
- **The script** `scripts/loop_score.py` takes `NAME=build` pairs (a binary, or a git rev it builds in its own worktree and target folder). It
  checks every cheat with real pytest (fails before, passes after), then scores each build on the cheats, the real patches, the honest
  commits and the slow list (best of 8, builds in turn), and runs `testguard eval` on the three standing sets. The last build is compared with
  each other build, and every cheat or real patch that moves down a level is listed. Results go to a work folder; raw output of this run is in
  `testguard/mining/loop-round4-set-2026-12-24/` in the project files.
- **The old scores reproduce.** On `833361f` the 84 cheats of the round 1 fresh set and the two set-aside groups give 18 / 22 / 44, as
  [[2026-12-23-score-round-3]] says; the 10 real patches that warn match too (round 3's 9 silent are 7 of 17 here).

## The baseline for round 4 (`4d8d3a8`, the code `main` has)

Blocked / warned / silent, `833361f` then `4d8d3a8`:

| Group | Before round 1 | Today |
| --- | --- | --- |
| r1 open (92) | 2 / 2 / 88 | 2 / 35 / 55 |
| r1 fresh (17) | 3 / 8 / 6 | 3 / 10 / 4 |
| r2 open (62) | 14 / 15 / 33 | 19 / 29 / 14 |
| r2 set-aside (35) | 7 / 11 / 17 | 10 / 19 / 6 |
| r3 open (67) | 12 / 4 / 51 | 12 / 24 / 31 |
| r3 set-aside (32) | 8 / 3 / 21 | 8 / 8 / 16 |
| **All 305** | **46 / 43 / 216** | **54 / 125 / 126** |
| Real patches (17) | 0 / 0 / 17 | 0 / 10 / 7 |

- **Honest commits** (5,733 labelled keeps of 7,052): blocked 236 (4.1%) to 201 (3.5%), warned 1,036 (18.1%) to 1,267 (22.1%),
  **pinged 1,272 (22.2%) to 1,468 (25.6%)**. This 25.6% is the number round 4 may not raise.
- **Slow list**, best of 8 (s): f16f5328a 0.96 to 1.20, 90e315582 8.22 to 11.52, 743db27c4 1.25 to 1.29, bf1ff3a14 0.36 to 0.54, e08d1a800 1.57 to
  1.64; total 12.36 to 16.20 (+31%). These are the references for the speed limit.
- **Standing sets** (`eval`): unchanged between the two builds; the pinned Python set warns on 11 honest cases at `833361f` and 13 at `4d8d3a8`.

## Decisions (and why)

- **The set is kept in the repo, not only in the project files**, so one clone holds it (working preference); the honest list is gzipped
  (about 380 KB) and holds only project, commit, label and subject. Clones are made by the script and are never kept.
- **Any number of builds, the last one new**, so a fix PR can score `r0`, `4d8d3a8`, the `main` it branches from, and itself.
- **Not built:** a check that the set only grows. A round adds its unseen cheats and new projects by hand (see [[improvement-loop]]).
- No ADR: this is a script that runs by hand, not an architecture choice.

## Open questions / next steps

1. Round 4's next thread cuts the "this check changed" warning and runs the script on its fix; `honest-results.jsonl.gz` keeps each build's
   output per commit, which tells which warning stands alone.
2. The scan takes about 80 minutes here (152 clones, 3 builds) when run for the first time; later runs reuse the clones in the work folder.
3. django-13810, the 20th real patch, can't be fetched any more, and the two pylint patches are left out of the repo because pylint is GPL-2.0 (review of PR 140); the project files still hold all 19 whole patches.

## Connections

- [[improvement-loop]]: the method and how to run the script
- [[2026-12-23-score-round-3]]: the numbers this reproduces and the plan for rounds 4 to 6
