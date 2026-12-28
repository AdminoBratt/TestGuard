---
title: "ADR 0020: approvals, terminal only and keyed to the exact diff"
type: decision
tags: [note, agent-safety, rust]
aliases: [approvals, testguard approve, PreToolUse hook]
created: 2026-12-17
updated: 2026-12-22
source: "[[2026-12-17-approvals]]"
status: seed
---

# ADR 0020: approvals, terminal only and keyed to the exact diff

## Context

Some test changes are meant: a feature was removed, a test was rewritten. Until now the only
way past a finding was to stop the agent by hand. [[0002-approvals-outside-the-repo]] set the
direction: approvals live outside the repo, keyed by a hash of the exact finding, and a
PreToolUse hook stops the agent from running `testguard approve`. It left open where on disk,
what the hash covers, and how hard the barrier is.

## Decision

- **`testguard approve [<base>]`** lists the findings no one has approved yet and asks the
  human to type `yes`. It refuses to run when stdin isn't a terminal. Claude Code's Bash tool
  has no terminal, so the agent's plain `testguard approve` fails even if the hook is missing.
  This is a speed bump, not a wall (see Consequences).
- **The store** is `approvals.txt` in the user's data folder: `$XDG_DATA_HOME/testguard/`,
  else `~/.local/share/testguard/`, `%APPDATA%\testguard\` on Windows. It holds one key per line.
  A store that can't be read blocks ([[0001-fail-closed]]).
- **A key is the hash of the finding's line plus every changed file's path and both versions.**
  So an approval covers exactly the diff the human saw: any later edit to a checked file, even
  one that keeps the same finding, blocks again.
- **The hash is git's blob hash** (the same value as `git hash-object --stdin`; since
  [[0068-hash-in-process]] computed in the process with `gix`). It adds no dependency, and an agent
  can't craft a second diff that has an approved key, as it could with a fast non-cryptographic hash.
- **`testguard hook pre-tool-use`**, on Claude Code's Bash tool, exits 2 when the call's
  `tool_input` names `testguard` and `approve`, or names `approvals.txt`. Only `tool_input` is
  read (with `serde_json`), so a repo path holding those words doesn't block every command;
  input that isn't JSON blocks. That catches `script -qec "testguard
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

- The terminal check costs one line and stops the plain attempt. The text match catches the
  obvious way around it. Neither is a wall: see Consequences.
- Keying to the whole diff is the fail-closed reading of "any change to that finding blocks
  again". A narrower key (only the finding's own file) would let an agent keep editing a
  helper in another file under an approval it already has.
- The data folder follows the XDG convention (the standard place Linux tools keep user data),
  so nothing new to learn, and it is outside every repo.

## Consequences

- **No wall against a determined agent.** It runs as the same OS user, every input to a key
  is public (the finding's text, the files, git's hash), and the store is a file that user can
  write. PR 17's review forged an approval this way from plain Bash, with the path split so
  the hook's text match missed it. A secret in the store wouldn't help, since the agent can
  read it too. The real fix is OS-level separation (the agent as another user, or a sandbox),
  which is out of scope. CI is the backstop: it reads no local store. Logged on [[blind-spots]].
  So approvals stop an honest or careless agent; a determined one has to do something plainly
  adversarial (compute keys, hide the path), which shows in the session's transcript.

- An honest edit after an approval needs a fresh approval. That is the price of the strict
  key; a human approves at the end of the session, when the agent is done.
- The PreToolUse hook matches text, so `t=testguard; $t approve`, or a script file that runs
  it, gets past the hook. Past the hook, the terminal check still stops it unless the agent
  fakes a terminal some way the text doesn't show. Logged on [[blind-spots]]. Since
  [[0039-local-guard-bypass]] `approve` also refuses in a shell Claude Code started.
- The hook also runs on file tools (Edit, MultiEdit, Write, NotebookEdit, MCP write tools by
  their `path`) and PowerShell, added in PR 21. A write is blocked when its path, normalized
  (`.`, `//` and `..` resolved by text), ends in `testguard/approvals.txt`, or when its folder is
  the store's folder on disk (`fs::canonicalize` of both, which sees through symlinks and
  Windows' other names for a file). At first the hook watched Bash only.
- A Bash command that only mentions both words, such as a commit message about
  `testguard approve`, is blocked. That's rare outside this repo.
- `serde_json` is a new dependency, for reading the hook input; matching the raw text also
  matched the session's `cwd` and `transcript_path` (PR 17 review).
- CI can't read a person's data folder, so the GitHub Action needs its own way to accept an
  approval (next M3 ticket).

## In short

An approval is pinned to the exact diff by a cryptographic hash, so it can't be stretched to
cover a later change, and the honest agent can't make one by accident. But an agent running as
the same user can always write the user's files, so against a determined one the local checks
are speed bumps; I say so in the docs, and CI, which the agent can't touch, is the wall.

Related: [[0002-approvals-outside-the-repo]], [[0014-stop-hook]], [[architecture]].
