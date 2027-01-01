---
title: Trial dashboard
type: map
tags: [note, testing]
created: 2027-01-01
updated: 2027-01-01
status: growing
---

# Trial dashboard

A private page Admino keeps for reading the metrics of every trial side by side. It is a
project artifact, not part of testguard and not in this repo (its file is in the project files,
`testguard/trial-dashboard/index.html`). The numbers are copied from [[loop-stats]] and the trial
logs; those stay the source of truth, and the dashboard's trial list only repeats them.

## What it shows

| View | Metric | Where it comes from |
| --- | --- | --- |
| Honest work | stops and warnings per 1,000 honest changes, and wrong stops where someone read them | each trial's log |
| Cheats | blocked, warned, silent of the trial's own cheat set | same |
| Speed | median check time, slowest where timed | same |
| All trials | every field, a dash where nothing was measured | same |

**Rules the page keeps:** no line joins trials, because each used its own projects, cheats,
readers and machine. A gap is a dash ("not measured"), never a zero. A trial's rates are shown
with its sample in words.

## How to add a trial

1. Write the trial's log first, with its numbers and where they came from ([[CONVENTIONS]]).
2. Add one object to the list `trials-data` at the top of the page file, in date order. Fields:
   - `id`, `label`, `date` (YYYY-MM-DD), `kind` (`round`, `exam` or `agents`), optional `level`
     (`quiet`, `balanced`, `strict`), `sample` (one line), `source` (the log's file name).
   - `honest`: `of` (commits or PRs), `blocked`, `wrong` (stops someone read and judged wrong,
     else `null`), `warned`, optionally `warnedWrong`.
   - `cheats`: `set` (what the cheats were), `of`, `blocked`, `warned`, `silent`.
   - `speed`: `median`, `p90`, `slowest` in ms, and `basis` (what was timed).
   - Anything not measured is `null`. Never write 0 for a gap.
3. Republish the page. The quick way: open the page, press "Add trial", fill the form, copy the
   JSON line it gives back, and ask Claude to paste it into the list and republish. A trial added
   only in the form lives in that browser and is lost on another device.

The three trials expected next (quiet and strict reruns, the false-alarm fixes, sending findings
to the agent) need no new field: the levels are `level`, and a trial that sends findings to the
agent is another row, with its own `sample`.

## Related

- [[loop-stats]]: the per-round numbers the first rows come from
- [[agent-round-1]], [[roadmap]]
