---
title: 2026-12-17 PostToolUse warning
type: log
tags: [note, agent-safety]
date: 2026-12-17
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# 2026-12-17 PostToolUse warning

## Goal

M3's early warning: tell the agent right after a file edit that it weakened a test, instead of
only when it tries to stop.

## What was done

- `testguard hook post-tool-use [<base>]`: the Stop hook's check, findings on stderr, exit 2,
  which Claude Code shows the agent after the edit.
- The README config has a PostToolUse entry for file tools, and a note on what it doesn't see
  (shell edits; the Stop hook catches those).
- A CLI test: a clean repo exits 0, a deleted test exits 2 with the finding and "Undo it now".
- The demo PR (PR 23) first hit a GitHub startup failure: `pull_request_target` now needs an
  Actions policy in public repos. Admino added one for `testguard.yml` only; the Action then
  failed the PR, he commented the approval code, the re-run passed, and PR 23 merged.

## Decisions (and why)

- [[0024-post-tool-use-warning]]: same check, earlier, file tools only.

## Open questions / next steps

- The block-and-warn tiers ([[0023-block-and-warn]]), then the fixer agent.

## Connections

- [[0024-post-tool-use-warning]]: the decision this session made
- [[roadmap]]: M3
