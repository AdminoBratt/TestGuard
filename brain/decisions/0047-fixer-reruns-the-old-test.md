---
title: "ADR 0047: the fixer reruns the old test on a changed-check warning"
type: decision
tags: [note, agent-safety, testing]
aliases: [changed checks in the fixer, keep both tests]
created: 2026-12-22
updated: 2026-12-22
source: "[[2026-12-22-fixer-reruns-old-test]]"
status: seed
---

# ADR 0047: the fixer reruns the old test on a changed-check warning

Status: accepted (Admino picked "Build the cheap half" on 2026-12-22). Extends [[0032-fixer-agent]].

## Context

A changed check only warns ([[0037-weakened-checks]]), because the diff can't tell a cheat from an
honest change. What can is a test run, and testguard runs none. A trial on 77 real changes
([[2026-12-22-fixer-trial]]) showed that the old test still passes on the new code for 19 of 38
cheats and 8 of 39 honest changes. Where it failed, an agent that was free to repair put back 10 of
15 cheats and also undid 3 of 16 honest changes, "sure" each time.

## Decision

On a changed-check warning the fixer runs the old test on the new code, and the result decides:

- **It passes:** the change wasn't needed. The old test goes back under its own name and the branch's
  version stays beside it, named `<test>_updated`.
- **It fails or can't run:** the fixer changes nothing and writes a note for the pull request: the old
  check, the new one, how it failed, and its opinion on whether it was meant.

It's a section in the fixer's instructions, used when someone runs the fixer. No hook starts it.

## Why

- Keeping both undoes no honest work: each test passed on the same code. Swapping the old one back in would have lost 5
  updated tests that passed too.
- Letting the agent repair the failing ones undoes about 1 honest change in 5, and honest changes are
  the common case, so it works against pinging the human less.
- testguard stays deterministic and fast: no Rust changed.

## Consequences

- Half of the cheats in the trial would still only get a note. The human reads it on the PR.
- A kept `_updated` test is sometimes useless (a loosened copy of the old one). It does no harm, and
  a person can delete it.
- The project's tests must run where the fixer runs. If they don't, every warning ends in a note.

## In short

The old test is the referee: if it still passes, both tests stay, and if it doesn't, a person
decides with a note in hand. The agent gets no vote on whether a change was honest, because in the
trial its confidence said nothing about whether it was right.

Related: [[0023-block-and-warn]], [[0032-fixer-agent]].
