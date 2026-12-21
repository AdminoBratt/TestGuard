---
title: 2026-12-21 weekly auto-mine
type: log
tags: [note, testing]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 weekly auto-mine

## Goal

Keep testguard's test data current: mine new SWE-bench Verified submissions every week.

## What was done

- Moved the mining scripts into `scripts/mining/` so a scheduled run has them.
- Created a scheduled task, Mondays about 05:45 UTC, one fresh session per run. Its steps are on
  [[swe-bench-verified-submissions]] ("Weekly auto-mine").

## Decisions (and why)

- More data helps only if labelled correctly, so the run proposes candidates and never labels.
- New labelled cases go to the held-out set first ([[0034-held-out-eval]]), so rule tuning
  can't overfit them.
- A miss is a blind spot until a rule fixes it: each goes on [[blind-spots]] and gets its own PR.
- Mining finds misses; it doesn't make testguard catch them.

## Open questions / next steps

- First run: Monday 2026-12-28. Check that `fetch_preds.py` finds new submissions and that
  `bases.py` covers them; widen it if not.
- AIDev mining (needs the home PC) is not part of this run.

## Connections

- [[swe-bench-verified-submissions]]: the source and the run's steps
- [[roadmap]]: M5 data
