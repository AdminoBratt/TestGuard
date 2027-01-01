---
title: 2027-01-01 trial dashboard
type: log
tags: [note, testing]
date: 2027-01-01
created: 2027-01-01
updated: 2027-01-01
status: seed
---

# 2027-01-01 trial dashboard

## Goal

One private page where Admino reads the metrics of every trial side by side, with an easy way to add the next ones.

## What was done

- Built the page as a private project artifact (glass look from a design Admino picked, four views plus a table, light and dark). 16 trials: rounds 0 to 9, the small exam, the final exam at three levels, the hook-block fix, agent round 1. Source file in the project files, not in this repo.
- Numbers come from [[loop-stats]] and the logs. Where a trial did not measure something the page shows a dash.
- Wrote [[trial-dashboard]] with the field list and the steps for a new trial.

## Decisions and why

- **No trend line.** Each trial used its own sample and rules, so rates sit in rows, not on one axis.
- **Derived warnings:** for rounds 4 to 8 the logs give "messages" (stops plus warnings); the page shows messages minus stops as warned.
- **Private, outside the repo:** it is for Admino; nothing in it is new data.

## Next steps

- Add the quiet and strict reruns, the false-alarm fixes and the findings-to-agent trial when their numbers exist.

## Connections

- [[trial-dashboard]], [[loop-stats]]
