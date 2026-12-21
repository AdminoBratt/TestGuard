---
title: 2026-12-21 agents act as botmino
type: log
tags: [note, agent-safety]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 agents act as botmino

## Goal

Test the switch: agent sessions now open PRs as the `botmino` GitHub account, and close the
agent-token blind spot.

## What was done

- Admino connected `botmino` at claude.ai/connect-github; `gh api user` in this session returns `Botmino`.
- Deleted the agent-token row in [[blind-spots]]: [[2026-12-21-approver-allow-list]] and
  [[2026-12-21-pin-approver-allow-list]] made CI count only listed approvers, and `botmino` is not listed.
- Roadmap "Blocked on" no longer waits on `botmino`.

## Decisions (and why)

- Row deleted, not rewritten: the fix adds no new blind spot or false block.

## Open questions / next steps

- Agents still never post `testguard approve`; the allow-list is the backstop, not permission.

## Connections

- [[0035-ci-approver-allow-list]]: the allow-list that makes this safe
