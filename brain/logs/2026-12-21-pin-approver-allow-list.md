---
title: 2026-12-21 pin approver allow-list
type: log
tags: [note, agent-safety]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 pin approver allow-list

## Goal

Move this repo's own `testguard` workflow onto the action commit with the approver allow-list
and the edited-comment fix ([[2026-12-21-approver-allow-list]]), so `botmino` can't approve.

## What was done

- One line in `.github/workflows/testguard.yml`: the action pin goes from `8cc1436...` to
  `1e17dc4...` (PR 79's merge commit). No `approvers` input set, so only the repo owner counts.
- Roadmap "Blocked on" and the agent-token row in [[blind-spots]] point here.

## Decisions (and why)

- Default `approvers` (the owner) rather than a listed login: nothing to keep in sync.

## Open questions / next steps

- The PR edits a protected file, so it fails `testguard` until Admino comments
  `testguard approve <code>` (agents never do). Nothing is pushed after that comment.
- Once merged, `botmino` may start; then delete the agent-token row from [[blind-spots]].

## Connections

- [[0035-ci-approver-allow-list]]
- [[roadmap]]
