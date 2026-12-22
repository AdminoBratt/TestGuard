---
title: 2026-12-22 improvement loop
type: log
tags: [note, agent-safety]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 improvement loop

## Goal

Write the round workflow Admino approved into the brain, with one stats page for his morning read.

## What was done

- [[improvement-loop]]: the six steps, what stays, what is added.
- [[loop-stats]]: round 0 row from today's numbers; I re-ran `testguard eval` on `main` for the cheat and honest counts.
- Linked from [[roadmap]] and the index.

## Decisions and why

- The loop runs until Admino says stop, replacing the "two rounds with no common hole" rule.
- Agent-as-judge was dropped today and is left out.

## Next steps

- Round 1 is started by the coordinator in its own thread and adds the next row.
- Windows timing of Python checks fills the empty cell when its thread finishes.
