---
title: 2026-12-22 local guard bypass
type: log
tags: [note, agent-safety]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 local guard bypass

## Goal

Item 6 of "Closing the six evasions" on [[roadmap]]: stop an agent from getting around testguard
on my machine by approving through a script or alias, or by committing straight to `main`,
without new blocks on honest work.

## What was done

- `src/diff.rs`: the base is the newest commit shared with a remote's copy of the base branch;
  the local branch only counts when no remote has it. The ".git/HEAD" warning in `check` now
  shows only in that case.
- `src/main.rs`: `approve` refuses in a shell Claude Code started.
- `src/approvals.rs`: a shell command that names the approvals folder is blocked.
- Tests: a commit on local `main` blocks until a remote has it, an honest one passes, a second
  remote and a lagging local `main` cause no block; `approve` in a faked terminal from the
  agent's shell stores nothing.
- The eval scores didn't move (the eval's repos have no remote).

## Decisions (and why)

- All in [[0039-local-guard-bypass]]. The one that nearly went wrong: `CLAUDECODE` looks like the
  variable to check, but VS Code terminals have it too, so it would have locked me out.
- No protected file changed, so the PR needs no approval from me.

## Open questions / next steps

- Routes that stay open are on [[blind-spots]]: moving `origin/main` locally, a repo with no
  remote, an unset variable, a forged key. CI stops them all on a pull request.
- Not measured: how often people leave approved test changes unpushed on `main`, the one new
  false block. If it shows up, a commit saved at session start is the fallback.
- The remaining items of the plan: 3, 1b, 4, 2a and 2b.

## Connections

- [[0039-local-guard-bypass]]: the decision
- [[0020-approvals]]: the approval design this hardens
- [[0014-stop-hook]]: the hook the commit to `main` got past
