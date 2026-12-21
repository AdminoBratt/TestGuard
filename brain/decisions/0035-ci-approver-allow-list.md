---
title: "ADR 0035: only listed approvers' comments count in CI"
type: decision
tags: [note, agent-safety]
aliases: [approver allow-list, approvers input]
created: 2026-12-21
updated: 2026-12-21
source: "[[2026-12-21-approver-allow-list]]"
status: seed
---

# ADR 0035: only listed approvers' comments count in CI

## Context

The GitHub Action ([[0021-github-action]]) counted a `testguard approve <code>` comment from
anyone with write access who isn't a bot. Agents in this project now post as their own GitHub
account, `botmino`, a write collaborator so it can push branches and open PRs. Its type is
"User", so its approve comment would have counted: an agent could weaken a test and approve
it itself, the exact thing testguard exists to stop.

## Decision

The action takes an `approvers` input: the GitHub logins whose comments count, separated by
commas or spaces, compared without case. It defaults to the repository's owner. A comment
counts only when its author is on the list **and** still has admin, maintain or write
permission. An empty list approves nothing (fail closed, [[0001-fail-closed]]).

An edited comment never counts (its `updated_at` differs from `created_at`). Anyone with write
access can edit another person's comment, and GitHub's REST API still names the original
author, so without this `botmino` could rewrite an old comment of an approver to hold its own
code (found in PR 79's review). An approver who edits their own approve comment posts a new
one instead.

The list lives in the workflow file, which `pull_request_target` reads from the base branch and
which is itself a protected file, so a PR can't add its own author to it. Not in
`testguard.toml`: the action reads that from the PR's checkout.

## Why

An allow-list, not a deny-list: like a guest list at a door instead of a list of people to
turn away, a new agent account is shut out without anyone remembering to add it. The repo owner
as default makes the common case (a personal repo) safe with no config. The check is a
`case` match in the step's existing bash loop; no new script or dependency.

## Consequences

- An organisation repo's owner is the organisation, which never comments, so it approves
  nothing until `approvers` is set. That is a block, not a pass.
- This repo's workflow pins the action to a commit, so the fix reaches its own PRs only when
  a later PR bumps that pin, which edits a protected file and needs Admino's approve comment.
- `tests/test_action_approvals.py` runs the step's own script against a fake `gh` and real
  `jq`, so the allow-list is tested where it lives.

## In an interview

My agents have their own GitHub account with write access, so "anyone who can write" was no
longer "a human". I switched CI approval to an explicit allow-list of human logins that
defaults to the repo owner, so a new bot account can never approve its own weakened test.
