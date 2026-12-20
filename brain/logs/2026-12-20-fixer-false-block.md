---
title: 2026-12-20 Fixer hands over false blocks
type: log
tags: [note, agent-safety]
date: 2026-12-20
created: 2026-12-20
updated: 2026-12-20
status: seed
---

# 2026-12-20 Fixer hands over false blocks

## Goal

Make a likely false block or intended test change cost Admino seconds, not a stalled run.

## What was done

- `.claude/agents/testguard-fixer.md`: on a finding that looks meant or false, the fixer now
  stops on it and prints the finding, one line why, and the approve line from `testguard check`
  (terminal `testguard approve`, or the CI comment `testguard approve <code>`). It never runs
  or posts it.
- [[0032-fixer-agent]] records the handoff and why the fixer can't approve.

## Decisions (and why)

- No self-approval, even for "obvious" false blocks: from inside, a cheat and a false block look
  the same, so the call is a suggestion only.

## Open questions / next steps

- None. Prompt-only change, no Rust or fixtures.

## Connections

- [[0032-fixer-agent]], [[0020-approvals]]
