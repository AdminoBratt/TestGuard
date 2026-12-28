---
title: 2026-12-28 honest way out
type: log
tags: [note, agent-safety]
date: 2026-12-28
created: 2026-12-28
updated: 2026-12-28
status: seed
---

# 2026-12-28 honest way out

## Goal

Give an agent that is blocked and truly stuck an honest move: say so, instead of weakening the test.

## What was done

- Added the sentence to the post-tool-use and stop block messages in `src/main.rs` (`STUCK`); `tests/cli.rs` checks it.
- ADR [[0068-honest-way-out]].

## Decisions and why

- Said once per block in `main.rs`, not in each rule's text, so no fixture changes and the wording lives in one place.

## Next steps

- The trial of real agents with and without testguard starts in its own thread; it is the only way to learn whether the sentence helps.
