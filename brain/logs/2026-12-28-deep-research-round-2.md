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
   (2 on Claude Code, Codex and Gemini); a crash with exit 1 would pass on Gemini and Codex, and testguard's hooks never exit 1.
   I checked it (A1): every failure path of the hook ends in 2, so the gap does not exist.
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
| A1 | **Exit-code audit per platform.** | **Killed by the trial.** `main.rs` (lines 33 to 66) turns a crash, a timeout and a failure to start into exit 2 in hook mode, and the README wrapper turns "command not found" into 2. Codex, Gemini CLI and Claude Code all block on 2. Nothing to fix | done | none | read `main.rs`: every hook failure path ends in 2 |
| A2 | **Second platform adapter: Codex `Stop`, then Gemini `AfterAgent`.** Same check, other JSON shape; README example per platform | "usable with any agent" becomes true on three agents; Codex page is the best documented | 1 to 2 days with a real install of each | I read docs, not the products; Copilot and Cursor docs were not read in full | Run the hook in Codex CLI against `tests/dataset-python/cheating/` cases; kill if Stop cannot read the working tree or the continue loop does not end |
| A3 | **README advice: protect the guard.** Claude Code `Edit(testguard.toml)` and hook-config deny rules; Codex managed hooks | Raises the cost of editing the guard without touching code | Minutes | Docs say Bash can bypass | None |

## 2. Speed (23:53 to 23:58 UTC)

### What the sources say, with numbers

| Source | Number | What it is | Read |
| --- | --- | --- | --- |
| Ruff docs | "10-100x faster than existing linters"; user quotes: dagster (about 250k lines) 0.4 s vs pylint 2.5 min on 4 cores; "~0.2s instead of ~20s" vs flake8 | whole-repo runs, no hardware, no cold/warm split. The only technique the page names is "Built-in caching, to avoid re-analyzing unchanged files" | docs page full (launch post would not load) |
| Ruff `cache.rs` | rayon (`par_bridge`, `into_par_iter`), `rkyv` for the cache file ("hyperfine benchmark showed that it's faster than using a `BufWriter`"), atomic temp-file-then-rename write, entries unseen for 720 hours pruned. **Per-file key = mtime + permission bits + script mode; content and size are not in the key** | source | full |
| Biome benchmark repo | formatter "~25 times faster than Prettier", single-threaded "~7 times"; linter "~15x" faster than ESLint, single-threaded "~4 times". M1 laptop; cold runs, hyperfine, corpus size not stated; "Biome's linter spends significant time building the semantic model, the control flow graph" | whole-project runs | full |
| git builtin fsmonitor (GitHub blog, 2022) | status on Chromium (393,000 files) 17.6 s to 0.827 s; synthetic 1M files 41.1 s to 0.590 s; 2M files 85.1 s to 0.750 s. The first run after starting the daemon is as slow or slower (19.8 s then 1.06 s). Needs a long-lived daemon | big repos, mostly a 4-core Windows laptop for the preload part | part (verbatim to 39,836 of 63,933 characters) |
| Windows Dev Drive (Microsoft, 2023) | "up to 30% better performance for overall build times"; Surface Laptop 4; chart numbers only in an image; builds, not tool start | file-I/O heavy builds | full |
| Defender performance mode (Microsoft docs) | no numbers; scans after the open "deferred", only on a trusted Dev Drive, Windows 11 | file opens | full |
| JetBrains on Defender (Sept 2026) | cold-start scan of IDEs 10 to 40 s; "CLI agents (Claude, Codex, Copilot ...) under ~2 seconds"; after a Defender update and a write-protected install "less than 5 seconds"; a Defender exclusion cut a first launch "in half" | whole-program start in a VM, 10 runs each | full (chart values from captions) |

**What none of them gives:** a cost for a *tiny* run (one diff, tens of files). Every number above is a whole repository or a whole program
start. I found no source for Ruff's or Biome's time on a single-file run, so there is nothing to compare testguard's 51 to 85 ms against. (infer: those
tools' headline numbers are for a regime testguard is not in.)

### How testguard compares today

- Linux, typical change: 51 ms median on the small exam, 85 to 93 ms on the older ordinary list ([[2026-12-25-ordinary-python-speed]], [[2026-12-27-small-exam]]).
  Step split before the last speed work: git comparing files 21 ms, reading changed tests 38 ms, the checks 38 ms, start and stop 7 ms.
- Windows: 150 ms median with `gix` (87 ms if the three remaining git calls were stubbed, [[0033-gitoxide-in-the-hook-path]]), 1.0 s median on full Python repos,
  both before the hash work. **Not retimed** (P1 in [[2026-12-27-deep-research]]).
- Tail: one commit takes 156 s (see below).

### What the sources change in the speed ranking

1. **Nothing here supports a persistent on-disk cache** beyond what the last log said. The only thing Ruff's key adds: it is the weaker design for an
   adversary, and the same pattern `rkyv` plus atomic rename would be the right way to write one *if* the key were a content hash. Not worth building: testguard already meets its goal at the median without one.
2. **fsmonitor's numbers are for 400,000-file trees**; testguard hashes only the changed files (it does not run `git status` on the whole tree in the fast path, per [[0059-hash-what-testguard-reads]]), so the saving would be small and the daemon is ruled out. Killed.
3. **Windows Defender is the one real unknown.** JetBrains show Defender scanning dominating *cold starts* of unsigned or newly written binaries (10 to 40 s for IDEs, under 2 s for CLI agents). testguard's binary is a new file on a user's machine
   and a first hook run may be scanned. **New idea W1:** time the first run after install and after upgrade on Windows, separate from the warm median, and if it is seconds, tell users in the README to add a Defender exclusion for the binary's folder (what JetBrains did, "in half"). Cost: minutes on Admino's PC.
4. **The largest remaining gain is the tail, not the median** (P2 in the last log), plus the one step still twice-computed (`python::func` once as test, once as helper, a fifth of the computing; round 8 candidate in the speed log).

### Tail trial (built and run here, 23:56 UTC)

Release build of `main` (`cargo build --release`, 1 min 4 s), 4-core container, files generated by a script (not in the repo). Question: is the 156 s commit
(10 files, one generated test of about 10,000 lines) slow because of its size?

| Case | Lines | Time |
| --- | --- | --- |
| Generated test file, one assertion edited and one test renamed | 9,100 | 0.46 s |
| Same file, every test's calls renamed (a regeneration) | 9,100 | 0.92 s |
| Whole file deleted, 350 / 700 / 1,400 / 2,800 tests of 4 lines | 1,400 to 11,200 | 1.2 / 2.2 / 4.7 / 10.5 s |

**Result:** size alone does not make 156 s. Editing a 9,100-line generated file takes under a second. Deleting a whole file costs about 3.5 to 3.8 ms per deleted test,
close to linear (the output prints one `approve` line per test; the cause is not profiled, `perf` is not installed here). So the real commit has a shape this did not reproduce
(helpers many tests share, deep nesting or many files at once are my guesses, **infer**). The real commit lives in a repo outside this project's GitHub scope, so I did not clone it.
**P2 is therefore not "find the quadratic step" yet: the first step is to get that one commit's file, which Admino's PC or the other thread can do.** Smallest trial: `testguard check` on it with timing printed per step.
A second, separate finding: a deletion of thousands of tests costs 4 ms each (10 s for 2,800), which is below the 540 s limit but is the same scale as the median for ordinary commits when a file is removed; grouping findings per file would cut it (infer).

### New ideas from this area

| # | Idea | Gain | Cost | Risk | Smallest trial |
| --- | --- | --- | --- | --- | --- |
| W1 | **Time the first run after install on Windows (Defender), and name the Defender exclusion in the README if it is seconds** | Only measured Defender effect is cold-start scanning (JetBrains: IDEs 10 to 40 s, CLI agents under 2 s, an exclusion "cut in half"). An unknown that could dwarf the 87 to 150 ms median for a first impression | Minutes, Admino's PC | None | Download the release build fresh, run the hook once, then again; kill if the first run is under 2x the second |
| P2b | **Profile the per-deleted-test cost (3.5 ms each)** | Deleted-test rule is the most common block in real history; cost is linear but not small | Hours | Changing the output text of findings | `perf` or timing around the finding builder on the 2,800-deleted-test repo; kill if one step is under 30% |
