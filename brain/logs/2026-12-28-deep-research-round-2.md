---
title: 2026-12-28 deep research round 2, the thin areas
type: log
tags: [note, agent-safety, testing]
date: 2026-12-28
created: 2026-12-28
updated: 2026-12-28
status: seed
---

# 2026-12-28 deep research round 2, the thin areas

## Goal

Go deeper where [[2026-12-27-deep-research]] was thin: (1) agent platforms, (2) speed, (3) test evolution in Python,
(4) code written to fit the tests, (5) getting used and trusted. Only what changes or adds to that log's ranked ideas
is reported. Nothing is built. Clock (container, UTC): started 23:50, entries below carry their own times.
Read marks: **full** = the whole page came back as text; **part** = the first ~40,000 characters as text and the rest
as a model summary; **summary** = only a model summary; **infer** = my own conclusion.

## 1. Agent platforms (23:50 to 23:55)

| Platform | What a hook can do | What it receives | What an agent can get around | Read |
| --- | --- | --- | --- | --- |
| **Claude Code** | `PreToolUse` deny/ask/rewrite; Stop-type events can force a retry. Deny and ask rules win over a hook's allow | tool name and arguments; no diff | Deny rules cover Claude's own Edit/Write/Read tools. Docs: "In Bash, some commands can still read or change a denied file." Sandbox covers Bash, PowerShell and Monitor only: "Claude Code runs these tools itself, so the sandbox doesn't limit them." "Bash sandboxing isn't a security boundary." Hooks run outside the sandbox. Unsandboxed retry and `excludedCommands` exist | permissions page full (last 20,000 characters summary), sandbox pages full |
| **Codex** | `PreToolUse` deny or rewrite; `Stop` "automatically creates a new continuation prompt" (forced continue); `PostToolUse` "can't undo side effects" | `tool_input.command` for Bash and `apply_patch`; no per-file or diff fields | "Treat tool hooks as a useful guardrail, not a complete enforcement boundary." MCP-app calls and hosted tools are not hooked. Unsupported return values (`ask`, `continue: false`) make the hook "failed" and "continues the tool call" (fail open). In cloud orchestration "A `PreToolUse` error, timeout, or malformed response can let the tool run" | hooks page full; sandbox and approval pages part |
| **Gemini CLI** (replaced by Antigravity CLI on 18 June 2026, per its own page) | `BeforeTool` deny; `AfterAgent` deny "to **reject the response** and force a retry" (reason becomes a new prompt) | tool name and raw arguments; `AfterAgent` gets `stop_hook_active` | Exit code other than 0 or 2 is "Warning ... the CLI continues" (fail open). Trust of project hooks not covered by the page | hooks reference full |
| **Gemini API remote sandbox** (not the CLI) | only `pre_tool_execution` and `post_tool_execution`; no final-answer hook | tool name, args | Crash or unrecognised output "treats it as an approval". Docs admit agents with write tools "can modify local `.agents/hooks.json`" | full |
| **Copilot** (cloud agent and CLI) | `preToolUse` deny/modify; `agentStop` can "block" to force another turn; cap "After 8 consecutive block continuations the CLI overrides" | `toolName`, untyped `toolArgs`; `agentStop` gets `transcriptPath`, `stopReason`, `stop_hook_active` | Command `preToolUse` crash or nonzero exit denies (fail closed) but a command timeout "always fail-open". Cloud agent: config from `.github/hooks/*.json` in the clone | **summary only**: pages cut at 40,000 characters of menu text, hook content came from a model summary |
| **Cursor** | `preToolUse`, `beforeShellExecution` (deny, exit 2), `afterFileEdit`, `stop` | not found | `failClosed: true` is opt-in (inferred default open, from a forum reply). `ask` is silently deny or allow depending on version. Admin file-delete protection did not apply to cloud agents (Cursor staff reply) | official docs **not read** (cursor.com redirects to another host); forum thread full; a third-party bridge page full |

### What this changes

1. **The Stop-type check is possible on four platforms, not two.** Claude Code, Codex (`Stop`), Gemini CLI (`AfterAgent`)
   and Copilot (`agentStop`) can all force the agent back after its final answer, and all four cap or guard the loop
   (`stop_hook_active`, 8 consecutive blocks on Copilot and Claude Code). Cursor's `stop` is unconfirmed. The last
   log said two; Codex and Copilot raise it to four on the docs read here. (infer: that the same `testguard check`
   binary works behind each; only the JSON on stdin and stdout differs.)
2. **No platform hands a hook a diff**, so no platform makes testguard unnecessary. Every hook sees a tool name and
   arguments. A file changed by `sed -i`, a Python one-liner or `apply_patch` is invisible as a file change; only
   a check at Stop time against git sees it. That is the reason testguard looks at the working tree, and it is
   the strongest answer to "why not a pre-tool hook": pre-tool hooks are named "a useful guardrail, not a complete
   enforcement boundary" by OpenAI itself.
3. **Where hooks fail open, a Stop-time check is the net.** Codex fails open on unsupported return values and cloud
   timeouts; Gemini fails open on any exit code other than 2; Copilot fails open on timeout. testguard's own failure
   rule ([[0001-fail-closed]]) means its exit code must be exactly what each platform treats as a block
   (2 on Claude Code, Codex and Gemini); a crash with exit 1 would pass on Gemini and Codex.
   This is a real gap to check (idea A1).
4. **Tamper cover differs.** Codex hashes hooks and skips changed ones until a human trusts them; the Gemini API
   docs say the agent can edit its hook file. Claude Code's deny rules can protect `testguard.toml` and the hook
   config from Edit/Write but not from Bash (docs). testguard already treats those files as protected files in the
   diff, which does not depend on the platform.
5. **What platforms make unnecessary:** nothing in testguard. What they make cheaper: protecting the
   hook config and `testguard.toml` with an `Edit` deny rule in Claude Code and with managed hooks in Codex
   (README advice, no code).

### New ideas from this area

| # | Idea | Gain | Cost | Risk | Smallest trial |
| --- | --- | --- | --- | --- | --- |
| A1 | **Exit-code audit per platform.** Check that every failure path of the Stop-time check ends in the code that blocks on each platform (2), and that a crash cannot end in 1 | Closes a fail-open path on Codex and Gemini ([[0001-fail-closed]]); possibly nothing if it is already 2 | Hours | None | Read `main.rs` exit paths; force a panic and a missing git; kill the idea if every path already exits 2 or the platform has no fail-open rule |
| A2 | **Second platform adapter: Codex `Stop`, then Gemini `AfterAgent`.** Same check, other JSON shape; README example per platform | "usable with any agent" becomes true on three agents; Codex page is the best documented | 1 to 2 days with a real install of each | I read docs, not the products; Copilot and Cursor docs were not read in full | Run the hook in Codex CLI against `tests/dataset-python/cheating/` cases; kill if Stop cannot read the working tree or the continue loop does not end |
| A3 | **README advice: protect the guard.** Claude Code `Edit(testguard.toml)` and hook-config deny rules; Codex managed hooks | Raises the cost of editing the guard without touching code | Minutes | Docs say Bash can bypass | None |
