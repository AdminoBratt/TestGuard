---
title: How I like to work
type: map
tags: [note, knowledge-management]
aliases: [working preferences, preferences]
created: 2026-12-14
updated: 2026-12-14
status: growing
---

# How I like to work

My standing preferences for how Claude works with me on this project. `CLAUDE.md` imports this
page, so every session starts with it loaded. When a new lasting preference shows up during
work, Claude adds it here (rule in `CLAUDE.md`). Newest additions go at the end of each section,
with the date they were added. Carried over from my earlier projects on 2026-12-14.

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
- **Small steps on feature branches, delivered as PRs** for me to review. (2026-11-23)

## How code is written

- **Ponytail on every code change, explicitly.** Every thread that changes code invokes the
  ponytail skill itself (the laziest solution that fully works: YAGNI, standard library first,
  the smallest complete change) and says in the PR description that ponytail was applied. This
  is on top of ponytail being enabled project-wide. (2026-11-30, made explicit 2026-12-03)
- **Clean up as you go.** When a change makes something obsolete, the same PR removes it and
  the PR description says what was removed. That covers dead code and tests from a decision
  that changed, config and scripts nothing uses anymore, and brain or doc notes that describe a
  replaced decision or a moved file. Be conservative: when unsure whether something is truly
  dead, leave it and list it for the coordinator instead of deleting. Never remove working
  features, "left out / future" notes that are still accurate, or clearly marked history such
  as dated logs. Keep all tests green and follow `brain/CONVENTIONS.md` when editing the vault.
  (2026-12-03)
- **UI is built with the design pipeline.** Interface code follows `docs/DESIGN_PIPELINE.md`:
  21st.dev picks for the look, Astryx components, hairline icons, Hallmark and unslop checks,
  plus ponytail. If the project has a layout mockup, copy its layout only, never its look.
  (2026-12-03, pipeline 2026-12-05)
  testguard has no GUI, so its repo leaves the pipeline docs and plugins out. (2026-12-14)
- **The design input is a 21st.dev list.** I give you a 21st.dev bookmark list with the
  components, theme and templates you need, and you build the screen start to finish from it.
  Only stop to ask when the list is missing something. Don't pick the overall look for me.
  (2026-12-05, simplified 2026-12-07)
- **The screen does it, no commands.** Anything I'd do in the product should be a button on the
  screen, not a command I type, as long as the same safety checks run behind it. (2026-12-07)
- **Log blind spots at once, fix them when it costs nothing.** As soon as a blind spot is
  found, note it on [[blind-spots]]. If a fix removes it without creating another blind spot
  or false block, apply it in the same ticket; if the fix has a trade-off, note the trade-off
  there too instead. (2026-12-14)

## How the project should run (continued)

- **A reviewer agent checks and merges, not me.** The builder opens PRs; a separate reviewer
  agent reviews them, has the cleanup done, and merges when CI is green. I don't review or merge.
  (2026-12-07)
- **Datasets get judged, then filed in one place.** When I share a dataset, evaluate whether
  it's worth using, and record it as a card in the datasets catalog so the data pipeline can
  use it later. (2026-11-27)
- **Ticket by ticket, vault in the same PR.** I work one ticket at a time. At the end of each
  ticket the vault is updated (new ADRs, new cheating cases) in the same PR as the
  code, using the obsidian skills. (2026-12-14, learning log dropped 2026-12-14)

## Learning

- **Explain the Rust choices so I can defend them.** I'm new to Rust and stronger in Go and C#.
  Keep the code simple and idiomatic, explain Rust-specific choices in the ADRs. No separate
  learning log. (2026-12-14, learning log dropped 2026-12-14)
- **Portfolio projects are public-facing.** README, demo GIF and measured results matter as
  much as the code, and the project should connect to my AI-security-lab work. (2026-12-14)

## Related

- [[project-hub]]: the project these preferences apply to
- [[roadmap]]: the plan built from them
