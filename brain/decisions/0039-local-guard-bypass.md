---
title: "ADR 0039: the base is what a remote has, and approve refuses the agent's shell"
type: decision
tags: [note, agent-safety, rust]
aliases: [local guard bypass, unpushed commits on main]
created: 2026-12-22
updated: 2026-12-22
source: "[[2026-12-22-local-guard-bypass]]"
status: seed
---

# ADR 0039: the base is what a remote has, and approve refuses the agent's shell

## Context

Item 6 of the six evasions on [[roadmap]]: an agent could get past the local hooks in two cheap
ways. It could commit a weakened test straight onto `main`, which moved the merge base (the
commit both sides share, the "before" photo) along with it, so the diff was empty. Or it could
run `testguard approve` from a script or alias that fakes a terminal, which the PreToolUse
hook's text match can't see ([[0020-approvals]]). CI blocks both on the pull request.

## Decision

- **The base is a remote's copy of the base branch, when there is one.** For base `main`,
  testguard takes the merge base of `HEAD` and `refs/remotes/<remote>/main` for every
  configured remote, and the newest shared commit wins. A commit on local `main` stays in the
  diff until it's pushed. The local branch is used only when no remote has the branch or none
  shares history with `HEAD`.
- **`testguard approve` refuses when `CLAUDE_CODE_CHILD_SESSION` is set.** Claude Code sets it on
  what its tool calls and hooks start, and scripts, aliases and faked terminals inherit it.
- **The PreToolUse hook also blocks a shell command that names the approvals folder**
  (`cd ~/.local/share/testguard && echo x >> app*`), not only `approvals.txt`.

Rust choices:

- **`merge_base` returns a tuple** `(Commit, bool)`, like Go's multiple return values; one caller
  doesn't justify a struct.
- **`.collect::<Result<Vec<_>, _>>()?`** turns a list of results into one result: the first
  error stops it, so a remote branch whose commit is missing blocks ([[0001-fail-closed]]).

## Why

- **A remote's copy, not a commit saved at session start.** The saved commit needs one more hook
  in every user's config and a state file the agent can write. Remote branches are already there.
- **All remotes, not just `origin`.** In a fork, `origin/main` lags behind `upstream/main`, and
  comparing with it would blame the user for everyone else's commits.
- **Replacing the local branch, not adding to it.** A local `main` that lags behind
  `origin/main` used to put other people's merged changes in the diff. Those false blocks go away.
- **`CLAUDE_CODE_CHILD_SESSION`, not the better known `CLAUDECODE`.** The
  [docs](https://code.claude.com/docs/en/env-vars) say IDE extensions set `CLAUDECODE` in their
  terminals too, so a human approving in VS Code would be refused.
- **Not built: blocking any file named `*approve*`**, the roadmap's first idea. It would block
  honest scripts, and the variable covers a script of any name. Reading the files a command runs
  was dropped too: `cat README.md` would block in any repo that documents testguard.

## Consequences

- Someone who works on `main` and leaves an approved test change unpushed sees it block again
  after the next edit, as it already does on a branch. Pushing clears it. Logged as a false block
  on [[blind-spots]].
- **Still open, since the agent runs as the same OS user** (each is on [[blind-spots]]): move the
  remote branch's local copy (`git update-ref refs/remotes/origin/main HEAD`), push to an
  unprotected `main`, work in a repo with no remote, unset the variable and fake a terminal in a
  script, or compute a key and write the store. Each takes a deliberate step an honest agent has
  no reason for. **CI is the wall**: it compares with GitHub's branch and reads no local store.
- Claude Code before v2.1.172 and other agents don't set the variable, and Claude Code doesn't
  set it for stdio MCP servers, so one that runs shell commands with a terminal isn't covered.
  There the terminal check and the text match are all there is.

## In short

testguard used to compare with local `main`, which the agent can commit to; now it compares with
the last `main` a remote had, so committing there hides nothing. `approve` also refuses inside a
shell Claude Code started, whatever script wraps it. A determined agent with a full shell can
still forge its way past, and CI is what stops that one.

Related: [[0014-stop-hook]], [[0020-approvals]], [[0035-ci-approver-allow-list]].
