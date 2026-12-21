---
title: 2026-12-21 approver allow-list
type: log
tags: [note, agent-safety]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 approver allow-list

## Goal

Admino made `botmino` a write collaborator for agents to post as. Make sure its
`testguard approve` comments never count in CI, so it can't approve its own weakened test.

## What was done

- `action.yml` has an `approvers` input (default: the repo owner); only listed logins that
  also have write access count ([[0035-ci-approver-allow-list]]).
- `tests/test_action_approvals.py` runs the step's script with a fake `gh`: the owner counts,
  `botmino` doesn't unless listed, a bot and a reader never do, an empty list approves nothing.
  Two of its three cases fail on the old action.
- README documents the input; the agent-token row left [[blind-spots]]; architecture updated.

## Decisions (and why)

- Allow-list over deny-list, defaulting to the owner: a new agent account is shut out without
  config ([[0035-ci-approver-allow-list]]).
- The list stays in the workflow (base branch, protected), not `testguard.toml` (PR checkout).
- Kept the write-permission check as well: removing someone's access still revokes them.

## Open questions / next steps

- A follow-up PR bumps the action pin in `.github/workflows/testguard.yml` to the merged
  commit. It edits a protected file, so Admino comments `testguard approve <code>` on it.
  Until then this repo's CI still runs the old action and would count botmino's comment.

## Connections

- [[0021-github-action]]: the action this changes
- [[roadmap]]: the pin bump is under "Blocked on"

## Review fix

PR 79's review found that anyone with write access can edit another person's comment while the
API still names the original author, so `botmino` could have rewritten an old approve comment of
Admino's. Edited comments now never count ([[0035-ci-approver-allow-list]]), with a test case.
