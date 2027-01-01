---
title: How I like to work
type: map
tags: [note, knowledge-management]
aliases: [working preferences, preferences]
created: 2026-12-14
updated: 2027-01-01
status: growing
---

# How I like to work

My standing preferences for Claude on this project. `CLAUDE.md` imports this page into every
session, and holds the operational rules these lead to; this page keeps the why. Newest
additions go at the end of each section, dated.

## Planning

- **Work backward from the outcome.** Start from the finished result, then pick the most
  efficient path to it. Skip steps that don't move toward it. (2026-11-25)
- **Interview me on major decisions only.** Before planning, ask (multiple-choice where
  possible) only about the major architectural decisions the vision left open — the forks that
  are expensive to reverse. Decide the small calls yourself and record them so I can veto; don't
  make me choose things that have a sensible default. (2026-11-23, narrowed 2026-12-07)

## Cost and tools

- **The free option by default.** Free and open-source tools; no paid APIs or subscriptions
  unless I ask. I'd rather wait than pay. (2026-11-25)

## How to explain things

- **Explain jargon in plain words**, with an everyday analogy the first time a term comes up.
  Don't assume prior knowledge. (2026-11-25)

## How the project should run

- **Automatic by default.** If something needs keeping up to date (logs, roadmap, architecture,
  this page), make it update itself as part of the work, not a chore for me. (2026-11-27)
- **One source of truth.** Each thing lives in one place and everything else links to it, so
  nothing goes stale. (2026-11-27)
- **Everything in the repo.** Code, notes and plans live together, so one clone gives a session
  the full picture. (2026-11-27)
- **Step by step, and Claude runs the commands.** When setting something up on my machine, go
  one step at a time, explain each step briefly, and run the commands for me; hand me a command
  only when Claude is blocked from running it. (2026-11-29)
- **Small steps on feature branches, delivered as PRs.** (2026-11-23)
- **A reviewer agent checks and merges, not me.** (2026-12-07)
- **Datasets get judged, then filed in one place**, as a card in the datasets catalog.
  (2026-11-27)
- **Ticket by ticket, vault in the same PR** (new ADRs, new cheating cases). (2026-12-14)

## How code is written

- **Ponytail on every code change, explicitly** (the laziest solution that fully works: YAGNI,
  standard library first, the smallest complete change), said in the PR. (2026-11-30, made
  explicit 2026-12-03)
- **Clean up as you go.** The PR that makes something obsolete removes it: dead code and tests
  from a changed decision, unused config and scripts, notes on a replaced decision or moved
  file. When unsure something is dead, leave it and list it for the coordinator. Never remove
  working features, still-accurate "left out / future" notes, or dated logs. (2026-12-03)
- **Log blind spots at once, fix them when it costs nothing**, on [[blind-spots]]; a fix with
  a trade-off is written there instead of applied. (2026-12-14)
- **Fewer false alarms, never at the price of a real cheat.** A fix that quiets testguard ships
  only when no known cheat drops a level. Replaces "a couple more cheats may pass" of
  2026-12-28 for this work. (2027-01-01)

## Learning

- **Explain the Rust choices so I can defend them.** I'm new to Rust and stronger in Go and C#.
  Keep the code simple and idiomatic, explain Rust-specific choices in the ADRs. No separate
  learning log. (2026-12-14)
- **Portfolio projects are public-facing.** README, demo GIF and measured results matter as
  much as the code, and the project should connect to my AI-security-lab work. (2026-12-14)

## Related

- [[project-hub]]: the project these preferences apply to
- [[roadmap]]: the plan built from them
