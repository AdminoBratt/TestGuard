---
title: 2027-01-01 rule promotion
type: log
tags: [note, agent-safety, testing]
date: 2027-01-01
created: 2027-01-01
updated: 2027-01-01
status: seed
---

# 2027-01-01 rule promotion

## Goal

Admino asked for two things after round 1: make "test on examples you weren't tuned on" a standard part of the workflow, and make a new rule start silent or warning and block only once proven, with false alarms under about 10%.

## What was done

- New page [[rule-promotion]]: the `Unseen:` line every rule-changing PR needs, the silent, warn, block stages with the evidence for each step, the step-down rule, and today's alarm types against the 10% bar (all over it on round 1).
- One pointer each from [[improvement-loop]] and `CLAUDE.md`. The collecting, splitting and scoring rules were not copied; they stay in [[improvement-loop]] and [[public-agent-work]].

## Decisions and why

- No code change: the stages use the existing levels, and "silent" is a branch build scored by `loop_score.py` and the agent-round runner, because testguard sends no data home.
- Step-down to silent is blocked when a known cheat would go unseen (Admino, 2027-01-01).
- Unchanged: every existing rule. Waiting for Admino: whether to keep all warnings (recommended) or step some down.

## Next steps

- Use the `Unseen:` line from the next rule PR on; the `pr-rules` check does not enforce it (editing a workflow needs Admino's approval), so reviewers check it.
- Next agent round on fresh PRs (ranks 680 to 799) gives per-type numbers again.
