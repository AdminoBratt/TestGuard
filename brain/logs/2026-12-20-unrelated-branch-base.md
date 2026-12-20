---
title: 2026-12-20 An unrelated branch named like the base is an error
type: log
tags: [note, agent-safety]
date: 2026-12-20
created: 2026-12-20
updated: 2026-12-20
status: seed
---

# 2026-12-20 An unrelated branch named like the base is an error

## Goal

The PR 71 review found a gap: a local branch named like the base that shares no history with
`HEAD` made the merge base fall back to the raw name, where a tag of that name could win.

## What was done

- `merge_base` in `src/diff.rs` now checks with `rev-parse --verify` whether `refs/heads/<base>`
  or `refs/remotes/<base>` exists. If one does, only it is used, and no merge base is an error
  (fail closed, [[0001-fail-closed]]). The raw name is tried only when neither ref exists
  (a commit, `HEAD~3`, a tag-only base).
- The tag test in `tests/cli.rs` gained an orphan branch `other` plus a tag `other` at `HEAD`;
  before the fix `check other` passed, now it errors.

## Decisions (and why)

- Cost: one extra `rev-parse` when the local branch exists. It is fast, and no new false block
  or blind spot, so nothing goes on [[blind-spots]].
- The "it fails the same way" line in [[2026-12-20-tag-and-replace-base]] was wrong for a tag;
  that log stays as history.

## Next steps

Nothing.
