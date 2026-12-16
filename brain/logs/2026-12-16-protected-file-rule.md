---
title: 2026-12-16 protected-file rule
type: log
tags: [note, agent-safety, rust]
date: 2026-12-16
created: 2026-12-16
updated: 2026-12-16
status: seed
---

# 2026-12-16 protected-file rule

## Goal

The fourth M1 rule: block a change that leaves the tests alone but stops them from running,
through CI, the Makefile, Claude Code's hook settings or testguard's own config.

## What was done

- `rules::protected` lists the protected paths; `rules::changed_protected_files` turns any
  added, changed or deleted one into a finding ([[0013-protected-file-rule]]).
- `diff` reads changed and untracked protected files next to the test files.
- Fixtures `ci-adds-short-flag`, `hook-settings-loosened`, `runner-and-guard-config` and the
  honest `honest-edit-unprotected-config`; a unit test for the path list; a CLI test through a
  real git repo (a changed Makefile and an untracked `.claude/settings.local.json`).

## Decisions (and why)

- Any edit to a protected file blocks, not only "bad" ones: understanding every CI format isn't
  deterministic or cheap. Approvals (M3) handle honest edits.
- The list is fixed in code, not in `testguard.toml`, so the agent can't shrink it.
- Gitignored `.claude/settings.local.json` is not read: it would block every developer who keeps
  one. The M3 PreToolUse hook is the better guard. Logged on [[blind-spots]].

## Open questions / next steps

- Next M1 ticket: `testguard hook stop`, with the hook config in the README.

## Connections

- [[0013-protected-file-rule]]: the decision
- [[blind-spots]]: the rows this added and moved
