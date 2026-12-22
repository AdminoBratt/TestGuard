---
title: "ADR 0014: the Stop hook"
type: decision
tags: [note, agent-safety, rust]
aliases: [stop hook, hook stop, gate the agent]
created: 2026-12-16
updated: 2026-12-22
source: "[[2026-12-16-stop-hook]]"
status: seed
---

# ADR 0014: the Stop hook

## Context

Capability 2 on [[product-vision]]: gate the agent. Claude Code runs a **Stop hook** each time
the agent says it's done, like a teacher checking the homework before the student can leave
the room. The hook is a shell command. If it exits with code **2**, Claude Code doesn't let the
agent stop and hands it the command's stderr as the reason. Any other non-zero code is only a
warning: the agent stops anyway. `testguard check` exits 1 on findings, so it can't be the hook
as is.

## Decision

- **A second command, `testguard hook stop [<base>]`.** Same checks as `check`, but findings go
  to stderr under one header line ("you can't stop yet, because these changes weaken the
  tests") and the exit code is 2. Errors were already exit 2 with stderr, so they block the
  agent too ([[0001-fail-closed]]).
- **Every block also prints a line to stdout.** Claude Code has a "missing script" guess: an exit
  2 with empty stdout whose stderr says "No such file" or "can't open" becomes a warning, and the
  agent stops. A finding's path is chosen by the agent (`.github/workflows/No such file.yml`),
  and a folder that's gone gives exactly that error, so without the stdout line both failed open
  (found in review).
- **It checks `CLAUDE_PROJECT_DIR`**, the folder the session started in, which Claude Code sets
  for every hook. The hook runs wherever the agent last `cd`-ed, so an agent that moved into a
  clean clone would otherwise be checked there. If the variable is set and the folder can't be
  entered, it blocks. Without the variable (run by hand) it checks the current folder.
- **The stdin JSON isn't read.** Nothing in it is needed: the folder comes from the variable
  and the verdict from git. That includes `stop_hook_active`, the flag hooks use to let the
  agent stop the second time round. testguard blocks every time until the tests are back; a
  human who meant the change presses Esc, until `testguard approve` exists (M3). Claude Code
  itself gives up after 8 blocks in a row (see Consequences).
- **The README's config is `testguard hook stop || { echo "testguard could not run"; exit 2; }`.**
  If the binary is missing, the shell says "command not found" with code 127, which Claude Code
  treats as a warning. The fallback turns that, and any other failure, into a block, and its
  `echo` keeps stdout non-empty for the reason above.
- **git is asked the hard way.** The hook runs where the agent can run git commands, so `diff`
  turns `core.fsmonitor` off on every call and reads files flagged `--skip-worktree` or
  `--assume-unchanged` from disk, and counts a missing assume-unchanged file as deleted; both
  flags made `git diff` skip an edited file (found in review). A missing skip-worktree file is
  let off, because sparse checkouts leave those off disk ([[blind-spots]]).
- **No clap yet.** Two commands fit a `match` on the argument slice; clap waits for `approve`
  and its flags.

Rust choices:

- **Matching on a slice of `&str`** (`["hook", "stop", base] => ...`): Rust can match the shape of
  a list and bind its parts in one arm, like a Go `switch` over `len(args)` plus the string
  checks in one line. The `String`s are borrowed as `&str` first, because string literals in a
  pattern are `&str`.
- **`if hook && let Some(dir) = ... && let Err(e) = ...`**: a "let chain" (Rust 2024) runs the
  next check only if the one before it matched, like nested `if`s without the nesting.
- **`std::env::var_os`**, not `var`: a path doesn't have to be valid UTF-8, and `var` would
  fail on one that isn't. `set_current_dir` takes the raw value as it is.

## Why

Exit 2 with stderr is the only way a Stop hook can send the agent back with a reason, so the
hook's output is shaped by Claude Code, not by us. Claude Code also documents a JSON answer on
stdout with exit 0 (`"decision": "block"`), but that needs JSON escaping and a mistake in it
would let the agent stop; a fixed stdout line next to exit 2 needs neither. A separate command keeps `check`'s exit codes
the usual CLI ones (1 = findings) for CI. Ignoring `stop_hook_active` trades a stuck agent on an
intended change for no way out for a cheating one; a stuck agent costs a keypress.

## Consequences

- An intended test change sends the agent back each time it tries to stop, until a human stops
  it (listed on [[blind-spots]] as a false block until approvals, M3).
- The block isn't endless: after 8 blocks in a row without a tool call in between, Claude Code
  overrides the next one and ends the turn with a warning, weakened test included. Seen in the
  recorded session ([[2026-12-16-recorded-stop-hook-session]]); why the cap isn't switched off is on [[blind-spots]].
- A weakening the agent commits onto the base branch itself is invisible, since the merge base
  moves with it ([[blind-spots]], trade-off). Since [[0039-local-guard-bypass]] that holds only
  where no remote has the base branch.
- The hook needs testguard on `PATH` and a base branch that exists; either missing blocks every
  stop, with the error on stderr.

## In short

testguard plugs into Claude Code's Stop hook: when the agent says it's done, `testguard hook
stop` diffs the project against the base branch and, if a test was weakened, exits 2 with the
findings on stderr. Claude Code then refuses to let the agent stop and shows it why. Every
failure, including a missing binary, also exits 2 with something on stdout, so Claude Code
can't mistake a block for a missing script: the gate fails closed.
