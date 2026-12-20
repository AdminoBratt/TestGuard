---
title: 2026-12-20 A tag or git replace can't move the base
type: log
tags: [note, agent-safety]
date: 2026-12-20
created: 2026-12-20
updated: 2026-12-20
status: seed
---

# 2026-12-20 A tag or git replace can't move the base

## Goal

The gitoxide spike found two ways to move the comparison base locally: a tag named like the
base branch, and `git replace`. Fix both if that adds no blind spot or false block.

## What was done

- Every git call gets `--no-replace-objects` next to `core.fsmonitor=false` (`GIT_FLAGS` in `src/diff.rs`).
- The merge base tries `refs/heads/<base>`, then `refs/remotes/<base>`, then the name as
  written, so a tag `main` can't beat the branch `main`. Commits and `HEAD~3` still work.
- One end-to-end test (`tests/cli.rs`) tags `main` at `HEAD`, then replaces the base commit;
  both made the diff empty before and block now.

## Decisions (and why)

- The fall-through is on any merge-base failure, not only a missing ref: no extra git call in
  the common case (the local branch exists). If the branch exists but shares no history with
  `HEAD`, the name as written is tried next; it fails the same way, so the run still errors.
- No new blind spot or false block, so nothing goes on [[blind-spots]]. Only a base that is
  *only* a tag still works, as the user named it.

## Next steps

Nothing; the spike PR (69) needs no change from this.
