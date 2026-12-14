---
title: "ADR 0002: approvals stored outside the repo"
type: decision
tags: [note, agent-safety]
aliases: [approvals outside the repo]
created: 2026-12-14
updated: 2026-12-14
source: "[[2026-12-14-set-up-project]]"
status: seed
---

# ADR 0002: approvals stored outside the repo

## Context

Some test changes are legitimate: a feature was removed, a test was rewritten. A human must
be able to say "this one is fine". The agent works inside the repo and can edit any file
there.

## Decision

`testguard approve` stores approvals in the user's data directory, outside the repo, keyed
by a hash of the exact finding (file, test, rule, old and new content). A PreToolUse hook
blocks the agent from running `testguard approve`.

## Why

If approvals were a file in the repo, the agent could write one, like a student who can sign
their own permission slip. Keying by the exact finding means an approval covers that one
change: if the agent changes the test again, the hash changes and it blocks again.

## Consequences

- Approvals don't travel with the repo, so CI needs its own way to accept an approved change
  (to be decided in M3, for example a PR label only humans can set).
- The PreToolUse hook is a speed bump, not a wall; the real wall is that the agent's session
  shouldn't have write access to the data dir. Protected-file rules cover the hook config.

## In an interview

The thing being guarded can't hold the key. Approvals sit where the agent can't write, and
each one is pinned to an exact change by a hash.

Related: [[0001-fail-closed]], [[architecture]].
