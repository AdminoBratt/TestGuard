---
title: 2027-01-01 weekly fresh agent PRs
type: log
tags: [note, agent-safety, testing]
date: 2027-01-01
created: 2027-01-01
updated: 2027-01-01
status: seed
---

# 2027-01-01 weekly fresh agent PRs

## Goal

Make fresh public agent PRs the main source of new examples, and point the paused "Weekly auto-mine" task at them ([[fresh-agent-prs]]). Asked by Admino in the reply he approved on 2027-01-01.

## What was done

- **Where it runs:** in the cloud. GitHub search and `git fetch refs/pull/N/head` both work there; the repo API of other projects is refused, so base commits come from git alone ([[0076-weekly-search-runs-in-the-cloud]]).
- **Script:** `scripts/mining/fresh_round.py` (`find`, `run`, `rows`), reusing `agent_round.py` (a `fetch` argument on `run_one`, and `pack` takes how many passes to read).
- **Trial on 2026-12-25 to 31:** 500 PRs found, 46 in MIT, Apache or BSD repos at most 2 per repo; 45 tried, 20 usable (25 skipped: no existing Python test changed, or base not found). Current main build (`0.1.1-50e7890`, balanced): 1 stop, 11 warnings, 8 passes. 17 cases read by two readers (12 non-passes + 5 passes): 0 weakened, 14 honest, 3 unclear; wrong stops 1 of 1, wrong warnings 9 of 11. 17 rows added to the label library with status `unseen`.
- **Cost of a week:** about 15 minutes of run time, no tokens in testguard, about 150,000 tokens for two readers on 17 cases.

## Decisions (and why)

- 20 usable PRs and 10 passes a week: keeps reading small after the usage limit was hit before.
- Labels go to `/mnt/project-files/testguard/labels/labels.jsonl` (agreed with the label-library thread), status `unseen`.
- Rules from [[agent-round-1]] kept: two blind readers, 3 repos before a rule, a read-for-tuning case is spent.

## Open questions / next steps

- The task is still paused. Turn it on for Monday 2027-01-04 after the trial is read; a week's reading list over 25 cases is cut to 25.
- Merge-commit PRs whose merge is older than the fetched history are skipped; count them each week.

## Connections

- [[fresh-agent-prs]]: the page for the weekly run
- [[public-agent-work]]: the plan
- [[swe-bench-verified-submissions]]: the benchmark mine it replaces
