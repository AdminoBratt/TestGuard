---
title: "ADR 0020: approvals, terminal only and keyed to the exact diff"
type: decision
tags: [note, agent-safety, rust]
aliases: [approvals, testguard approve, PreToolUse hook]
created: 2026-12-17
updated: 2026-12-17
source: "[[2026-12-17-approvals]]"
status: seed
---

# ADR 0020: approvals, terminal only and keyed to the exact diff

## Context

Some test changes are meant: a feature was removed, a test was rewritten. Until now the only
way past a finding was to stop the agent by hand. [[0002-approvals-outside-the-repo]] set the
direction: approvals live outside the repo, keyed by a hash of the exact finding, and a
PreToolUse hook stops the agent from running `testguard approve`. It left open where on disk,
what the hash covers, and how hard the wall is.

## Decision

- **`testguard approve [<base>]`** lists the findings no one has approved yet and asks the
  human to type `yes`. It refuses to run when stdin isn't a terminal. Claude Code's Bash tool
  has no terminal, so the agent's plain `testguard approve` fails even if the hook is missing.
- **The store** is `approvals.txt` in the user's data folder: `$XDG_DATA_HOME/testguard/`,
  else `~/.local/share/testguard/`, `%APPDATA%\testguard\` on Windows. It holds one key per line.
  A store that can't be read blocks ([[0001-fail-closed]]).
- **A key is the hash of the finding's line plus every changed file's path and both versions.**
  So an approval covers exactly the diff the human saw: any later edit to a checked file, even
  one that keeps the same finding, blocks again.
- **The hash is git's** (`git hash-object --stdin`: SHA-1 with collision detection, or SHA-256
  in a SHA-256 repo). It adds no dependency, and an agent can't craft a second diff that has
  an approved key, as it could with a fast non-cryptographic hash.
- **`testguard hook pre-tool-use`**, on Claude Code's Bash tool, exits 2 when the command names
  `testguard` and `approve`, or names `approvals.txt`. That catches `script -qec "testguard
  approve"`, which fakes a terminal.
- `check` and `hook stop` drop approved findings. `eval` doesn't, so the score stays the
  same on every machine.

Rust choices:

- **`std::io::IsTerminal`** (standard library since Rust 1.70) for the terminal check: one
  call, no crate. Go's equivalent needs `golang.org/x/term`.
- **The approval code returns `Result<_, String>`**, like the rest of the crate, and `?` passes
  errors up to `main`, which blocks on any of them.
- **The stdin writer runs on its own thread** while git's output is read, so a large diff
  can't fill both pipes and hang. It's the classic pipe deadlock; in Go you'd do the same with a
  goroutine.

## Why

- The terminal check is the real wall and costs one line. The text match is a speed bump, but
  it catches the obvious way around the wall.
- Keying to the whole diff is the fail-closed reading of "any change to that finding blocks
  again". A narrower key (only the finding's own file) would let an agent keep editing a
  helper in another file under an approval it already has.
- The data folder follows the XDG convention (the standard place Linux tools keep user data),
  so nothing new to learn, and it is outside every repo.

## Consequences

- An honest edit after an approval needs a fresh approval. That is the price of the strict
  key; a human approves at the end of the session, when the agent is done.
- The PreToolUse hook matches text, so `t=testguard; $t approve`, or a script file that runs
  it, gets past the hook. Past the hook, the terminal check still stops it unless the agent
  fakes a terminal some way the text doesn't show. Logged on [[blind-spots]].
- An agent can write `approvals.txt` with the Edit or Write tools (the hook only watches
  Bash). Claude Code asks before writing outside the project unless permissions were loosened.
  Logged on [[blind-spots]].
- A Bash command that only mentions both words, such as a commit message about
  `testguard approve`, is blocked. That's rare outside this repo.
- CI can't read a person's data folder, so the GitHub Action needs its own way to accept an
  approval (next M3 ticket).

## In an interview

The thing being guarded can't hold the key. An approval sits where the agent can't write, it
is pinned to the exact diff by a cryptographic hash, and only a person at a real terminal can
make one. The hook that watches the agent is a speed bump; the terminal check is the wall.

Related: [[0002-approvals-outside-the-repo]], [[0014-stop-hook]], [[architecture]].
