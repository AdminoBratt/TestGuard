---
title: "ADR 0024: the PostToolUse hook warns right after an edit"
type: decision
tags: [note, agent-safety, testing]
aliases: [post-tool-use hook, early warning]
created: 2026-12-17
updated: 2026-12-17
source: "[[2026-12-17-post-tool-use-warning]]"
status: seed
---

# ADR 0024: the PostToolUse hook warns right after an edit

Status: accepted (M3, [[roadmap]]).

## Context

The Stop hook ([[0014-stop-hook]]) only speaks when the agent says it's done. By then it may
have built a lot of work on top of a weakened test, and undoing it costs more. Claude Code runs
a PostToolUse hook after each tool call; when it exits 2, the agent sees its stderr next to the
tool's result, and the tool's change stays (the [Claude Code hooks docs](https://code.claude.com/docs/en/hooks)).
Think of a smoke alarm next to the final inspection: it doesn't stop the building, but you hear it the moment the
smoke starts.

## Decision

- `testguard hook post-tool-use [<base>]` runs the same check as `hook stop`, in
  `CLAUDE_PROJECT_DIR`, and on findings prints them to stderr with "Undo it now" and exits 2.
- The README matches it on file tools (`Edit|MultiEdit|Write|NotebookEdit|mcp__.*`), not Bash:
  a check after every shell command would cost ~110 ms each time for little gain, and the Stop
  hook catches shell edits anyway.
- It doesn't read stdin. Like the Stop hook it checks the whole diff, not the one edit, so a
  finding from an earlier edit is repeated after each later edit until it is undone or approved.
- An error exits 2 too, with the reason, as everywhere else (fail closed, [[0001-fail-closed]]).
  It can't stop anything here, but the agent hears that testguard couldn't check.
- It doesn't print the stdout line the Stop hook needs: that workaround is for Claude Code's
  Stop event only.

## Why

The same check in an earlier place gives the agent the news while undoing is cheap, with no new
rule and no new way to be wrong. The Stop hook and CI stay the walls. When the block-and-warn
tiers arrive ([[0023-block-and-warn]]) this hook is where the agent sees the warnings.

## Consequences

- One more ~110 ms check per file edit (median on full repos, [[0019-hook-speed]]).
- Repeating an old finding after every edit is noisy if the agent ignores it, but that agent
  is blocked at Stop anyway.

## In an interview

The Stop hook is the gate; the PostToolUse hook is the early warning. Both run the same
deterministic check, so there's nothing new to trust, and in Rust it's one more arm in the
`match` on the arguments (a slice pattern with `mode @ ("stop" | "post-tool-use")`) instead of
a second code path.

Related: [[0014-stop-hook]], [[0020-approvals]], [[0023-block-and-warn]].
