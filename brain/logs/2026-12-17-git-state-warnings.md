---
title: 2026-12-17 git-state warnings
type: log
tags: [note, agent-safety]
date: 2026-12-17
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# 2026-12-17 git-state warnings

## Goal

Next block-and-warn PR ([[0023-block-and-warn]]): the four *Warn* rows on [[blind-spots]]
where git itself hides a change from the diff, so no rule ever sees it.

## What was done

- `testguard check` now warns when:
  - the base branch is checked out (`HEAD` is `refs/heads/<base>`), so commits on it are part
    of the base and never compared;
  - a protected file is ignored by git (`git ls-files --others --ignored`, limited to the
    protected names and folders so a big `target/` isn't walked);
  - a skip-worktree file is missing from a folder a sparse checkout includes (a sparse
    checkout leaves out whole folders, so a lone missing file was likely deleted);
  - a clean or process filter applies to a protected or watched file (Go files behind one are
    compared byte for byte since PR 31).
- Only `check` shows them. They hold for every edit in a session, so the PostToolUse hook
  would repeat them after each tool call to an honest agent working on `main`; the Stop hook
  ignores warnings anyway. The first two cost git calls the hooks don't need, so they run in
  `check` only; the last two come free from work `changed_files` already does.
- `testguard eval` ignores them: each case's repo is set up on `main`.

## Decisions (and why)

- Warn, not block: each of these is mostly honest (an ignored `settings.local.json`, solo work
  on `main`, git-crypt), which is why the rows were trade-offs.

## Next steps

- The parser-based *Warn* rows, one PR each.

## Connections

- [[blind-spots]]: the four rows this builds
- [[0023-block-and-warn]]: the warning tier these use
