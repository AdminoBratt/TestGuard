---
title: 2026-12-29 init command
type: log
tags: [note, agent-safety]
date: 2026-12-29
created: 2026-12-29
updated: 2026-12-29
status: seed
---

# 2026-12-29 init command

## Goal

The gap Admino asked to close: nothing set up the Claude Code hooks, so pip and binary users copied them by hand.

## What was done

- `testguard init` and `testguard --version` ([[0071-init-command]]); unit tests for the merge and a CLI test that runs `init` twice, on a broken file, and then `check`.
- README, CHANGELOG (Unreleased), architecture page updated.

## Open questions / next steps

- Planned for v0.1.1: **do not merge before v0.1.0 is tagged.**
- Not tried on a real Windows Claude Code install; the hook strings are the README's.
