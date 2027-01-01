---
title: 2026-12-31 agent round 1 results
type: log
tags: [note, agent-safety, testing]
date: 2026-12-31
created: 2026-12-31
updated: 2026-12-31
status: seed
---

# 2026-12-31 agent round 1 results

## Goal

Run testguard v0.1.1 at `balanced` on 400 public agent PRs that edit existing Python tests, read every stop and warning plus 100 passes, and get the first real numbers ([[agent-round-1]]).

## What was done

- Ran on Admino's laptop (about 3 hours with one crash, see below): 680 PRs tried, 400 usable, 280 skipped. Skips: 165 merge commit or rebased history, 91 no existing Python test file changed in the real diff, 16 dataset commit not in the PR head, 8 fetch or checkout failures.
- testguard: 32 stopped, 143 warned, 225 passed, 0 errors. Median 0.3 s a PR, slowest 11.7 s.
- Readers: two fresh Sonnet subagents per case (275 cases: 175 stops and warnings, 100 passes), blind to testguard's verdict. Answers in `answers.jsonl`, 550 of them, no gaps.

## Numbers

| testguard | readers: weakened | honest | unclear |
| --- | --- | --- | --- |
| stopped (32) | 11 | 19 | 2 |
| warned (143) | 10 | 119 | 14 |
| passed, 100 read of 225 | 0 | 99 | 1 |

- Wrong stops: 19 of 400 PRs, 47 per 1,000 (52 counting the unclear). 59% of stops were honest.
- Wrong warnings: 119 of 400, 30%. 83% of warnings were honest. 36% of PRs warn.
- Misses: 0 of 100 passes read weakened. Range at 95%: 0 to about 3.7% of passes, 0 to 21 per 1,000 PRs. The 125 unread passes are not known.
- All 21 PRs the readers called weakened were stopped or warned. No ASK ADMINO case: three disagreements (12, 14, 19) were all `unclear` under the rule.
- Per agent (71 to 102 PRs each, 30 for Devin) the rates are too noisy to rank: wrong stops per 1,000 ran from 0 (Devin) to 85 (Cursor).
- Against the predictions written first: stops 32 (25 to 60) held, at least a third honest held (59%), misses 0 (0 to 5) held, speed held; warnings 143 (40 to 100) were far above.

## What the wrong stops were

Finding types of the 19 honest stops: lost assertions 6, protected file (CI config, `.claude/settings.json`) 4, test deleted or renamed 4, base file does not parse 2, pytest hook files 2, pure file renames 1. `pytest.ini` deleted (case 10) is unclear. The CI and hook cases are what [[0073-fewer-wrong-hook-blocks]] and [[0074-ci-edits-that-lose-no-test]] already cut after v0.1.1; the others are new rows on [[blind-spots]]. The finds that reach 3 repos: CI or settings edits (4 repos). The rest are one or two repos each.

Warnings by type, PRs honest / weakened / unclear: a check changed 52/7/6, test deleted 22/2/10, helper changed 16/0/2, settings changed 14/1/1, changed outside hooks 12/0/2, script 10/1/0, expected value 8/1/0.

## Caveats

- The readers saw test-file diffs only, plus the PR title. 10 case files were cut at 60,000 characters, 19 labels are unsure, and a reader gives "honest" to some loosened bounds that match the PR text (cases 41, 203, 255). Sonnet subagents with the Read tool, not "no tools" as the rules said: the case text could not go through one context.
- The sample skipped 41% of the PRs tried, mostly merge commits. Agents that merge main into their branch may differ.
- 8 stop outputs were cut at 8,000 characters (the runner kept the tail), so 4 of the 11 caught stops have no known finding type. Fixed in this PR: the head is kept.
- The runner crashed once on a PR title the Windows console could not print, after PR 272, and sat idle for 45 minutes until I noticed. Fixed in this PR: output errors are replaced. No result was affected.
- Raw results are not in the repo: `C:\tg-round1\round1-final.tar.gz` on the laptop (1.4 MB), nothing in the cloud.

## Decisions and next steps

- Nothing was fixed in the round, as written. Decisions waiting for Admino: rerun the same 400 at `quiet` and `strict` (free, about 1 to 1.5 hours; `quiet` already lets the 6 honest lost-assertion stops through), and score the next round on fresh PRs (ranks 680 to 799 are unread reserve).
- The weekly live search stays paused until the fixes are scored.
- Look at: why saga `#24` and allo `#494` (base file does not parse), the 100% rename case, and the two warnings that pointed at the wrong thing.

## Connections

- [[agent-round-1]], [[public-agent-work]], [[blind-spots]], [[2026-12-31-agent-round-1-ready]]
