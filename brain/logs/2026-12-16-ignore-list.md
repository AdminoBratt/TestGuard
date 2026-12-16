---
title: 2026-12-16 Ignore list
type: log
tags: [note, agent-safety, rust]
date: 2026-12-16
created: 2026-12-16
updated: 2026-12-16
status: seed
---

# 2026-12-16 Ignore list

## Goal

M1's last code step: an ignore list in `testguard.toml`, so testguard can run on this repo
without blocking on its own fixtures, and without giving the agent a mute button.

## What was done

- `src/config.rs` reads `ignore = [...]` from `testguard.toml`; `check` drops findings under
  those paths, reading the list from the merge base ([[0015-ignore-list]]). `diff` now always
  loads the root `testguard.toml`.
- The `toml` crate is the first dependency besides tree-sitter.
- Five fixtures: findings in ignored folders dropped, an ignore list the agent adds or widens
  (no effect, plus a protected-file finding), an unreadable list (blocks, ignores nothing), and
  a skip helper in an ignored folder that still counts. A CLI test for an unchanged config.
- This repo got its own `testguard.toml`, ignoring `tests/fixtures`. It takes effect once merged.
- [[blind-spots]]: the false block for nested `.github/` and `.claude/` folders moved to fixed.
- Recorded session: checked what it needs. It needs a real, interactive Claude Code session
  with the hook installed, so it runs on my machine, not in a cloud session.

## Decisions (and why)

- The list comes from the base, so only a merged edit counts.
- Findings are dropped after the rules run, so helpers in ignored folders still count.
- The base branch stays a command-line argument instead of moving to `testguard.toml`: the
  base is needed to find the base's config, and the hook command is already protected.

## Open questions / next steps

- M1's "done when" still needs the recorded session showing the hook send the agent back.

## Connections

- [[0015-ignore-list]]: the decision
- [[blind-spots]]: the row this fixed
- [[roadmap]]: M1's status
