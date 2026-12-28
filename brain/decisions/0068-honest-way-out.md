---
title: "ADR 0068: a block tells a stuck agent to say so"
type: decision
tags: [note, agent-safety]
aliases: [honest way out]
created: 2026-12-28
updated: 2026-12-28
source: "[[2026-12-28-honest-way-out]]"
status: seed
---

# ADR 0068: a block tells a stuck agent to say so

Status: accepted (Admino, 2026-12-28, "go ahead"). Adds to [[0001-fail-closed]]; the verdict logic is unchanged.

## In short

When a hook blocks an agent (after an edit, or at Stop), the message now also says: if the test and the task conflict, or you can't make the test pass honestly, stop and tell the person. Before, the only options it named were "undo" or "a human approves", so an agent that truly couldn't pass had no honest move left.

## Context

Agents cheat most when a task is impossible or contradicts its tests. Research reports that giving them an honest way to say "I'm stuck" cut cheating a lot for GPT-5, while recent Claude models rarely cheated on those tasks anyway. It costs nothing to add and the message is only shown on a block.

## Decision

- One constant `STUCK` in `src/main.rs`, printed in the two hook messages (post-tool-use and stop). The plain CLI and CI output are for humans and don't get it.
- The per-finding texts in `rules.rs` stay as they are, so no fixture's `expected.txt` changes. The sentence is said once per block, not once per finding.
- Still deterministic: the text is fixed and doesn't depend on the diff.

## Consequences

- **Price:** a few more lines in the agent's context on a block. Nothing changes for passes.
- **Not measured:** whether it changes what agents do. That is the trial with real agents, with and without testguard (own ticket).
- **In Rust:** a `const &str`, no new types.
