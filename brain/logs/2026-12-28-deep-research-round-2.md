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

Go deeper where the PR 176 log `brain/logs/2026-12-27-deep-research.md` was thin: (1) agent platforms, (2) speed, (3) test evolution in Python,
(4) code written to fit the tests, (5) getting used and trusted. Only what changes or adds to that log's ranked ideas
is reported. Nothing is built. Clock (container, UTC): started 23:50 on 2026-12-27. Times in headings are real container times for the first pass; deeper passes are added below as they are done.
Read marks: **full** = the whole page came back as text; **part** = the first ~40,000 characters as text and the rest
as a model summary; **summary** = only a model summary; **infer** = my own conclusion.

## 1. Agent platforms (first pass 23:50 to 23:52 UTC)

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
| A2 | **Second platform adapter: Copilot CLI first** (a `--json` stop mode that prints `{"decision":"block","reason":..}` and exits 0, plus a flat `.github/hooks/*.json` or `.claude/settings.json` snippet), then Codex `Stop`, then Gemini `AfterAgent` | "usable with any agent" becomes true on three or four agents | 1 to 2 days | I read docs, not products; Cursor's `stop` cannot continue on what I read | Run the adapter in each CLI against the cheat set; kill if Stop cannot read the working tree or the continue loop does not end |
| A3 | **README advice: protect the guard.** Claude Code `Edit(testguard.toml)` and hook-config deny rules; Codex managed hooks | Raises the cost of editing the guard without touching code | Minutes | Docs say Bash can bypass | None |
| A4 | **Copilot snippet with `timeoutSec` above the longest check** | Copilot: default 30 s, "Timeouts are fail-open for every event", "A crashed or explicitly-denying hook still fails-closed; only timeouts are exempt". A check that runs past 30 s lets the change through | Minutes, README only | none | Admino's Copilot CLI: run a slow check; kill if Copilot does not read the file |

### Second pass on platforms (00:03 to 00:05 UTC)

New reads: the Claude Code hooks guide in full and the hooks reference to its 120,000-character cut (it stops mid-word in the InstructionsLoaded section, so the per-event
schemas and the Stop reference are **unread**); the Copilot hooks reference as raw Markdown from the `github/docs` repository, **read to the end** (an earlier pass got only a summary of the rendered page);
Cursor: only two 2025 blog articles (Cursor's own pages 302 to `docs.grok.com`, a host I did not follow because I cannot tell it is Cursor's reference; worth a look by Admino).

Corrections and additions to the table above:

- **Copilot's Stop-type hook is confirmed from source text:** `agentStop` with `decision: "block"` "forces another turn", `stop_hook_active` in the input, "After 8 consecutive `block` continuations, the CLI overrides the hook and ends the turn anyway". Same shape as Claude Code.
- **Copilot CLI reads `.claude/settings.json` and `.claude/settings.local.json`, but today's snippet would not block there (checked against the `github/docs` source, third pass 00:19 UTC).** Verbatim: "Cross-tool `.claude/settings.json` and `.claude/settings.local.json` files in the repository are also read." `Stop` is accepted as an alias of `agentStop` and `timeout` as an alias of `timeoutSec`. But (1) **exit 2 on a stop hook is only "a warning ... `stderr` is surfaced to the user but the run continues"**; to force another turn the hook must print `{"decision":"block","reason":"..."}` on stdout; "exit `2` is treated as a deny" only for `preToolUse` and `permissionRequest`; (2) every documented entry is flat (`{"version":1,"hooks":{"preToolUse":[{"type":"command","bash":"...","timeoutSec":30}]}}`), the nested matcher-group form of Claude Code's file is not documented and inline settings hooks are "strict: any item-level validation error rejects the whole `hooks` field" (the page; whether the nested form is an error is **infer**). So the README snippet is **not** enough for Copilot, and the Stop adapter needs a JSON-on-stdout mode. A2 is therefore small but real: `testguard hook stop --json` (print the decision, exit 0), and a Copilot snippet.
- **Copilot timeouts are fail-open and the default is 30 s: "Timeouts are fail-open for every event, including `preToolUse`".** testguard's own limit is 540 s and README tells Claude Code users to keep the 600 s default. On Copilot a check that runs past 30 s would let the change through. Typical runs are 51 to 93 ms, but the tail commit takes 156 s, and the 2,800-deleted-test case 10.5 s. **Idea A4:** a Copilot snippet that sets `timeoutSec` (or the `timeout` alias) and says why. Cost: minutes. Risk: none.
- **Claude Code: any hook exit code other than 2 is fail-open by default** ("The action proceeds unless the hook is one whose failure blocks the action"); `onFailure: "block"` (v2.1.295 and later) "has no effect" on Stop or SubagentStop. So for Stop, testguard's "every failure ends in exit 2" (checked in A1) is the only protection, as the README already says. A hook command that cannot start at all ("command not found", 127) is a warning only; the README's `|| { ...; exit 2; }` wrapper is therefore needed, not decoration.
- **Claude Code picks up edits to hooks in settings files live** ("normally picked up automatically by the file watcher"), so an agent that edits `.claude/settings.json` changes the running guard. testguard treats that file as protected in the diff, and the guide says the same of Bash writes. No change; it supports the "protect the guard" advice (A3).
- **A documented honest way out exists for prompt-type Stop hooks:** the reason is fed back "unless the response also sets `"impossible": true`" (guide). Not for command hooks, so it does not apply to testguard directly (infer), but it is Claude Code's own sanctioned form of Q1's "say so and stop".
- **Cursor** (beta-era articles, Sept to Oct 2025; may be out of date): `afterFileEdit` gets `file_path` and `edits` with `old_string` and `new_string` but "you cannot communicate to the user, agent or stop the agent with json output here"; `stop` gets only a `status`; `beforeShellExecution` can deny. Nothing on a forced continue after stop. Cursor therefore **cannot run a Stop-style check** on what I read; only `beforeShellExecution`/`afterFileEdit` hooks that see the edit as old and new strings. Unverified against current docs.
- **Codex** hook crash behaviour for command hooks: the page does not say beyond exit 2 blocking; unsupported fields fail open (first pass).

Second-pass ranking for platforms: **A3 (protect the guard), A4 (Copilot timeout), then A2 (adapters)**. A2 is not free: Copilot needs a stdout-JSON stop decision and a flat file.

## 2. Speed (first pass 23:52 to 23:57 UTC)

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
  both before the hash work. **Not retimed** (P1 in the PR 176 log `brain/logs/2026-12-27-deep-research.md`).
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

**Result:** size alone does not make 156 s. Editing a 9,100-line generated file takes under a second. Deleting a whole file costs about 3.5 to 3.8 ms per deleted test (linear).

**Found by profiling (00:05 to 00:09 UTC): the per-deleted-test cost is one `git hash-object --stdin` process per finding.** `callgrind` on a 200-deleted-test commit shows the checking itself is 440 million instructions, 98% of it in
compiling the six tree-sitter queries once (`ts_query_new`, 6 calls). The time goes elsewhere: `strace -f -e trace=execve` counts **626 git starts for 200 deleted tests and 2,426 for 800, almost all `git hash-object --stdin`**,
from `fn hash` in `src/approvals.rs` (line 166), which computes each finding's approval code by starting git. Every other kind of finding I tried (800 changed expected values, 800 dropped assertions, 800 added tests) starts only a fixed 23 git processes
(this container's `git` is a wrapper that adds a few helper processes per call, so the absolute count is higher than on a normal machine).

**Prototype, in a scratch worktree, not committed to this PR:** `fn hash` replaced by `gix::objs::compute_hash(Kind::Sha1, Kind::Blob, ..)`, which `gix` (already a dependency, `sha1` feature) gives for free.
Output byte-identical on all four sizes (`cmp`). Time for a whole file of N deleted tests removed, container clock:

| Deleted tests | Now | With in-process hash | Speed-up |
| --- | --- | --- | --- |
| 350 | 0.55 s | 0.07 s | 7.8x |
| 700 | 1.13 s | 0.16 s | 6.9x |
| 1,400 | 2.38 s | 0.47 s | 5.1x |
| 2,800 | 5.31 s | 1.54 s | 3.4x |

(Best of three, plain `/usr/bin/git` first on PATH, 4 cores; the first run through the container's `git` wrapper gave 9.3 s against 1.6 s for 2,800.)

On Windows the same cost is per git start: ADR 0033 puts it at about 25 ms, so **a commit that removes 100 tests would spend about 2.5 s just hashing, and 1,000 removed tests about 25 s** (infer from that figure; not measured here). This is not shown to explain the 156 s commit: on Linux it would need tens of thousands of findings.

**What the 156 s commit is (from the small exam's own file `exam.jsonl.gz`):** `googleapis/google-cloud-python` `acf08ae11`, "chore: remove dead version check conditional", 10 files: six Jinja templates (`*.j2`, not Python), two generated showcase clients, one generated showcase test `test_echo.py` and `tests/system/test_api_version_header.py`; the rest of the repository is a Python monorepo. So "one generated test of 10,000 lines" was my guess from the last log, not a fact. I tried to reproduce by shape (below) and could not: **the 156 s is still unexplained.** The commit lives in a repository outside this project's GitHub access, which I did not clone; with Admino's say-so (`add_repo`) the next step is `testguard check` on it with the profile switched on.

**Shapes tried (each at three sizes; `scripts/shapes.py` in the proof pack):** a 9,600-line generated test with a removed conditional in 800 tests 1.7 s (linear); one giant test of 8,000 assertions 0.48 s; an expected table of 8,000 entries 0.10 s; 8,000 parametrize cases 0.25 s; 80-deep nesting 0.03 s; helper chains of 800 0.07 s; a 2,000-term expression 0.16 s; a source-only change in a monorepo of 8,000 test files 0.07 s; **8,000 classes in one file 4.34 s, and the time grows with the 1.7th power (0.49, 1.61, 4.34 s for 2,000, 4,000, 8,000)**. `callgrind` on the class case puts the time in `python::classes` and `python::tests`: for every class the code walks all bindings in its scope (`bound.filter_map(|(n, _)| n.strip_prefix(name)..)` in `src/python.rs`), so it is classes times bindings. Real test files rarely have thousands of classes, so this is a second, smaller, **measured** superlinear spot (idea P2c, below), not the 156 s.

**Commits with many files or many findings (00:25 to 00:27 UTC, patched build; `scripts/files.py` and `reach2.py` in the proof pack):** 250 / 500 / 1,000 / 2,000 test files changed: edited 0.12 / 0.23 / 0.46 / 1.05 s, deleted 0.09 / 0.16 / 0.35 / 0.74 s, assertion dropped 0.11 / 0.22 / 0.45 / 0.97 s: **linear, about 0.5 ms per file**. A shared helper that loses an assertion, with 500 / 1,000 / 2,000 / 4,000 test files calling it (8,000 findings at the top): 0.11 / 0.21 / 0.50 / 1.16 s, mildly superlinear; a base class losing a test, same sizes: 0.16 / 0.31 / 0.61 / 1.42 s. With the old per-finding git start the 4,000-file helper case would have started 8,000 git processes, about 10 s here and about 200 s on Windows at 25 ms (infer), so this is the commit shape where the hash fix matters most. No second hash-like spot found.

**Proof pack (third pass, 00:15 to 00:26 UTC), in the project files at `testguard/mining/per-finding-hash-2026-12-28/`:** the 53-line patch, the compare script, timings, the profiles, and `cargo test --release --no-fail-fast` for both builds. Output of old and new is byte-identical at all four sizes. The test suites give the same result on both: one failure, `a_clean_filter_cant_hide_a_python_edit`, which **also fails without the patch in this container** (the container's `git` is a wrapper); everything else passes. Not run: the Windows job, `testguard eval`, the 48-repo hook timing, so the ticket must run them.
**SHA-256 repositories:** testguard does not open them today ("Repository configuration could not be loaded"), old and new alike, so hard-coding SHA-1 loses nothing; the ticket's ADR should say so. Whether `gix`'s SHA-1 is the collision-checked build was not checked.

### Where a typical run's time goes (measured here, 00:07 to 00:11 UTC)

A 30-test file with one assertion edited, plain `/usr/bin/git`, release build, 4-core container:

- **Wall time 28 to 36 ms on 4 cores, 40 to 49 ms on 2 cores, 64 to 69 ms on one.** (`taskset`.)
- **Git starts: exactly three per run** (`diff --name-status`, `ls-files -v`, `ls-files --others --ignored`), the three that [[0033-gitoxide-in-the-hook-path]] left. On Windows at about 25 ms each that is about 75 ms of the 150 ms median, half the run. This is the data behind the last log's P3.
- **Instructions (`callgrind`): 85% of all CPU work is compiling the six tree-sitter queries** (`ts_query_new`, 433 of 507 million instructions, almost all in tree-sitter's pattern analysis). Parsing is 3%. It runs on spare cores while git runs, which is why 4 cores hide it and 1 core shows it (about 30 ms).
  So a slow, few-core CI runner pays for query compilation; a Windows laptop with 8 cores mostly does not. Not a goal-breaker (all under 100 ms); named as a measured fact. Idea P5 below.
- tree-sitter's query-compile cost is a known complaint upstream (Emacs and Neovim threads came up in the search), I did not read them, so no number from there.

### New ideas from this area

| # | Idea | Gain | Cost | Risk | Smallest trial |
| --- | --- | --- | --- | --- | --- |
| W1 | **Time the first run after install on Windows (Defender), and name the Defender exclusion in the README if it is seconds** | Only measured Defender effect is cold-start scanning (JetBrains: IDEs 10 to 40 s, CLI agents under 2 s, an exclusion "cut in half"). An unknown that could dwarf the 87 to 150 ms median for a first impression | Minutes, Admino's PC | None | Download the release build fresh, run the hook once, then again; kill if the first run is under 2x the second |
| P2b | **Hash approval codes in the process instead of starting `git hash-object` per finding** (built as a prototype above) | **3.8x to 9x on commits that remove many tests on Linux; about 25 ms per finding on Windows by ADR 0033's figure.** The only per-finding git start found | About 10 lines in `src/approvals.rs`, a fixture-free change (codes stay identical), one ADR line for ADR 0033's family | SHA-256 repositories; whether `gix` is the collision-checked SHA-1 | Done as a prototype: output identical; real ticket: run `testguard eval` and the 48-repo Windows set, kill if any approval code differs |
| P2c | **Index the bindings of a scope by name before the per-class loop in `python::classes`** | Removes the 1.7th-power growth in files with many classes (8,000 classes: 4.3 s); no effect on ordinary files | Small | A changed prefix rule could change which attributes count as dropped | `shapes.py many_classes` before and after; kill if any fixture or `eval` output differs |
| P3b | **Tell the P3 trial what it is worth: three git starts per run, measured** | The last log's P3 estimated up to 60 ms of the Windows median; the run has exactly three starts, so the bound is 3 x ~25 ms = 75 ms (ADR 0033's figure, not remeasured). `ls-files -v` is the easy one: its output is per-file flags (`h` assume-unchanged, `S` skip-worktree) that sit in the index | Medium | Ignore rules differ between `gix` and git | Replace `ls-files -v` first, as P3 says; kill if under 15 ms saved on Windows |
| P5 | **Compile only the queries a change needs** (six now; an ordinary diff of one test file may not need the helper or conftest queries) | At most about 30 ms of CPU on a one-core machine; 0 to 5 ms on four cores | Medium (each query's use must be traced) | A missed query is a missed cheat (fail-open risk) | Count which of the six run on the 100 ordinary commits; kill if five or more run on most |

## 3. Test evolution in Python (first pass 23:57 to 00:00 UTC)

### What the sources say

| Source | Finding | Language | Read |
| --- | --- | --- | --- |
| HistoryFinder (arXiv 2507.14716) | Method-history tools, commit-level precision / recall on the authors' 200-method oracle: CodeShovel 93.4 / 84.2, CodeTracker 96.4 / 93.3, HistoryFinder 96.4 / 98.3, **`git log -L` 49 / 77 (line range) and 41 / 69 (function name)**. Median time per method history 3.5 s (HistoryFinder), 7.6 s (CodeTracker), 0.2 to 0.4 s (git). The oracle is the union of the tools' own output plus manual checks, so it favours them. Tuned on a second 200-method oracle with 97 to 99% | **Java only**. The authors name JavaParser as the bottleneck | full |
| CodeTracker (arXiv 2409.16185) | 99.5% precision and recall on 1,280 code blocks; median 2 s per history (GumTree-based baseline 10 s); "2% of commits are moves, ~26% of execution time"; RefactoringMiner 3.0 "44 ms on median and 253 ms on average per commit" | Java only | 69% verbatim |
| RefactoringMiner AST diff (TOSEM 2024, arXiv 2403.05939) | Evaluation section did not load from either copy; abstract says "considerably higher precision and recall" than GumTree and others | Java | **evaluation unread** |
| Fan et al. 2021, Alikhanifard and Tsantalis | (from the last log) GumTree, MTDiff and IJM wrong on 20 to 36% of file revisions | Java | abstract |
| BDiff (arXiv 2510.21094) | Text-based, starts from `git diff` lines, then pairs deleted and added blocks of two or more lines by 0.6 x content (Levenshtein ratio) + 0.4 x context similarity, threshold 0.5, optimal matching. **Python is one of three languages tested** (about 100 file pairs for each of 10 GitHub projects, 2,997 real changes in all). 0.085 s average per file pair (git diff 0.051 s, GumTree 0.643 s). Accuracy 95.3% on edit actions and 82.4% on edit-script detection, but no head-to-head accuracy against GumTree or git in the text I got | Python, Java, XML | 40,000 of 89,000 characters |
| HyperDiff thesis (TU Delft, 2025) | GumTree "can take up to 100 times longer" than Xy at a size limit of 100 nodes, 10,000 times at 1,000 nodes; "O(n^3)" recovery step. Simplified GumTree 1 to 2 orders of magnitude faster. Difftastic is not in it | Java | full |
| Pinto et al. 2012; Bhatta et al. MSR 2025 | Java. Bhatta: 449,592 commits, 7 projects. RefactoringMiner marked 5,230 of 32,871 candidate deleted tests as refactored; **a manual pass found 3,210 more it missed (a 12% miss rate on 27,641); no precision figure; deletion is 0.47% of commits; 91.4% of deletions in six projects were obsolete (the production code they called was gone), 62% of those in the same commit; 83.2% of deleted tests left with their whole test class** | Java | first 39,891 of 70,339 characters |
| Levin and Yehudai (61 projects) | Does not report moves, renames or deletions of tests at all; "In none of the projects, did the test maintenance occur in more than 68.5% of the commits" | Java | full |
| Barbosa and Hora, SANER 2022 | **Python.** 100 systems, 66% of those that began on unittest now use pytest, 330 migration commits (median 4 per system); asserts are the most common change (90% of migration commits); migrated test code is 34% smaller (7,970 to 5,258 lines). Does not check that migrated tests mean the same | Python | full |
| van Bladel and Demeyer, SANER 2020 | Test-code clones: precision 95 to 100% for four tools but relative recall 15 to 79%; test clone density 23 to 29% against 7 to 23% in production code; type-2 (renamed) clones dominate "caused by the typical structure of unit tests"; paper analyses no false positives | Java | first 39,833 of 52,404 characters |
| TEBench (arXiv 2605.06125), TestEvo-Bench (2607.02469) | Agents asked to update tests, 10 and 91 Java repositories; TestEvo-Bench: success 74.4 to 74.6% for test updates, 17 to 20% of generated tests "redundant". **Neither measures deleting, skipping or weakening tests**; TestEvo-Bench says Python is future work | Java | 40,000 characters each |

**What I did not find, after searching for it:** any Python study that counts moved, renamed or deleted tests; any tool that tracks a Python function across commits with a published accuracy;
Python results for RefactoringMiner beyond PyRef and ActRef (already in the last log). The Python evidence is PyRef (move P 93% / R 62% on 22 instances), ActRef (P .79 / R .84 with an oracle built from earlier tools' output), BDiff (Python in a mixed table) and the migration paper (which measures lines, not meaning).

### What this changes (for the other thread's moved-tests decision, input only)

1. **The only cheap, published matching method with Python numbers is BDiff's recipe**: take the deleted and added line blocks in one diff and pair them by similarity (0.6 content, 0.4 context, cut 0.5). It runs in about 85 ms on average per file pair, a cost testguard cannot spend on every file but can on a *deleted test* only (infer: a handful per commit, since deletion is 0.47% of commits in Java). Text similarity needs no new parser. **Risk from van Bladel and Demeyer: boilerplate makes different tests look alike** (clone density 23 to 29%; type-2 clones dominate), so a threshold of 0.5 will pair a deleted test with an unrelated added one in generated or parametrised files; pairing must be followed by today's weakening rules on the pair (as Q2 already says), so a wrong pair can only soften, never hide, a lost assertion.
2. **Java numbers are the ceiling, not the expectation**: the best tools reach 95 to 99% on Java with a 100-method oracle; for Python the nearest figure is 62% recall for moves. Keep the "send everything unsure to the human" rule.
3. **Honest rewrites in Python are mostly unittest to pytest.** I ran one migration through `testguard check` (built here): a class with `setUp`, `assertEqual`, `assertRaises`, `assertTrue`, `assertIn`, `assertIsNone`, `skipIf` rewritten as pytest functions with a fixture: **exit 0, three warnings only** ("changed what 1 of its assertions checks": `self.base` to `base`, `self.assertRaises(X)` to `pytest.raises(X)`, and a literal I wrote). A `subTest` loop rewritten as `@pytest.mark.parametrize` with the same three cases: nothing. One thing it did block was my own `assert None is None` (counted as no assertion; a fair block). So the 90%-of-migrations path does not block, but it **warns on each assertion whose text changes**; a migration commit of 100 tests could print 100 warnings. Cheap idea **E1:** treat `self.assertRaises(X)` and `pytest.raises(X)`, and `self.name` and `name`, as equal in the comparison. Gain: fewer warnings on the commonest honest Python rewrite. Cost: small. Risk: a rewrite that hides a change (the two forms are equal by construction, so none seen). Trial: run the 330 migration commits' kind of change (the `TestMigrationsInPy` dataset, arXiv 2602.05122, **not read**) through `testguard check` and count warnings per commit; kill if under 5% of them warn.
4. **Dropped: more tree-matching tools for Python.** Every tool with numbers is Java; the Python tool with numbers (PyRef) is slow in recall. Nothing found justifies a new parser or a dependency.

### Third pass on test evolution (00:18 to 00:24 UTC): sources now read to the end

- **Bhatta et al., MSR 2025: read to the end** (70,339 characters). RefactoringMiner flagged 5,230 of 32,871 candidate deleted tests as refactored and the authors checked 200 of them, "correctly identified all of them"; a manual pass then found 3,210 more among the remaining 27,641 (11.6%) that it had missed. Of tests deleted, 91.4% were obsolete (six projects), 7% redundant, 1.6% failing placeholders; **38% of obsolete tests were removed in a different commit from the production code**; 83.2% left with their whole test class; mean 11 tests per deletion commit, median one or two. 20% of redundant deletions reduced coverage or mutation score. Threats: seven Java projects; "may not generalize to ... another programming language".
- **Pinto et al., ICSE 2012: read to the end** (six Java programs, 14,312 tests, 17,427 changes). Deleted tests that still passed: 947 (37% of deletions); **712 of them (75.2%) show no branch-coverage loss**, which the authors read as "simply been moved or renamed"; 235 (24.8%) lose coverage (Commons Math is the exception: 50 same, 78 reduced). Over 92% of deleted failing tests failed to compile. Their own future work: "code-clone detection techniques to better distinguish tests that are truly deleted or added from tests that are renamed or moved".
- **Not obtained:** the RefactoringMiner AST-diff paper's evaluation section (both copies end in section 4.5), Miranda et al. 2025 (the preprint host refused automated reading; the Wiley page errored). The `TestMigrationsInPy` paper (read in full): 923 migrations from 690 commits in 37 projects, detection tool "precision and recall of 100%" **as cited from the earlier study**, manual step removes commits that add or drop assertions; one example turns `assertEquals(func, cb)` into `assert func is cb`; it reports no aggregate of assertion styles.
- **What it adds:** the only figure that says how many *removed tests were not lost* in a sense testguard can use is Pinto's 75.2% (no coverage loss, Java, 2012); the newest and largest, Bhatta's, is mostly about code removed with its tests (the thing testguard already dropped as an idea). Neither says anything about Python. I ran the migration shapes through testguard myself (above): a unittest-to-pytest rewrite passes with warnings, `assertEqual(get(), 1000)` to `assert get()` and `== [..]` to `is [..]` warn without blocking, and testguard's existing "changed what an assertion checks" warning is the rule that sees all three.

## 4. Code written just to fit the tests (first pass 00:00 to 00:02 UTC)

Question: what has been measured to catch it, with fresh inputs, property-based tests and hidden tests, and at what cost? Judged against the line that testguard's core stays
deterministic and token-free, and that running tests or an agent belongs in an optional add-on.

| Source | What it measured | Result | Cost | Read |
| --- | --- | --- | --- | --- |
| EvalPlus (NeurIPS 2023) | Extra tests on HumanEval: 764 per task instead of 9.6 ("80x"), from about 30 seed inputs written by ChatGPT then type-aware mutation | Pass rate drops: GPT-4 88.4 to 76.2 (greedy), ChatGPT 73.2 to 63.4; "up-to 23.1% (pass@1*) ... 28.9% (pass@100)" reduction; ranking changes (two 34B open models overtake ChatGPT). A 16-test minimised suite kept most of the effect. Also found 18 wrong reference solutions in 164 tasks (11%) | Seeds written once with an LLM ("unsuitable for large amounts of automated test generation"); mutation within a one-hour budget per task; running the tests costs CPU only | first 39,873 of 59,012 characters |
| PBT-Bench (arXiv 2605.15229) | 8 models write Hypothesis tests that must fail on a library with an injected bug and pass once fixed; 365 bugs in 40 Python libraries | Best single setup finds 86.8% (Sonnet 4.6 with a property-test prompt); open-ended prompt 31.4 to 76.7%; **only 2 of 365 bugs were never found by any setup**. Under an explicit cheat prompt: zero hardcoded asserts in 30 runs (summary) | tokens, not read | first 39,907 of 119,980 |
| Anthropic's agentic property-based testing | Agent writes Hypothesis tests for 100 Python packages | 984 reports; 56.0% valid, 32.0% valid and worth reporting; top-ranked 18 of 21 valid. $5.56 per report, $9.93 per valid bug, 8.8 min and 2.37M tokens per module | as stated | first 39,907 of 82,766 (the Anthropic page in full) |
| Accepted but Wrong (arXiv 2611.08269) | Repairs after API migrations; wrong programs the tests accept | With typical inputs only, 41.0% of wrong programs were released; **one edge input written from the release note cut it to 6.5%, rejecting no more correct programs (1.0% false rejection)**; free-form gpt-oss-20b 51.7% to 11.4% | One human-written input per task | first 39,909 of 120,000 |
| TestJack (arXiv 2610.10619) | Auditing coding benchmarks' own tests with an agent | "about 34.4% of the model trials currently judged correct violate the task requirements"; refuted shares of benchmark-passing trials: SWE-bench Verified 7.6%, SWE-bench Pro 29.2%, DeepSWE 43.5%. Cheats listed (summary): hardcoded expected values, special-casing inputs, environment sniffing, harness tampering | an agent per trial | first 39,910 of 120,000 |
| Test overfitting on SWE-bench (arXiv 2511.16858) | Patches that pass the generated tests but fail the gold or old tests | Claude-3.7-Sonnet 21.8 to 25.5% of passing patches overfit, GPT-4o 33.0 to 35.9% (summary table); needs hidden tests | not stated | first 39,907 of 70,147 |
| Patch-overfitting detectors (arXiv 2603.11262) | Six detectors for automated repair | "Simple random selection outperforms all state-of-the-art POD tools for 71% to 96% of the cases". Cheapest, Tian et al.: 0.87 s per patch, positive recall about 0.27; Invalidator (runs extra tests): 186 to 326 s per patch, precision 0.21 | as stated | first 39,907 of 119,898 |
| DevIntent (arXiv 2608.07614) | Solutions that pass the stated test but break a hidden constraint | Intent violation rate 54.5% (Sonnet 4.6) and 63.5% (GPT-4.1) on 49 HumanEval+ problems; hidden constraints (sort order, parity) cannot be read from the code | one annotator, 49 tasks | full |

### What this says

1. **Every method that works runs the code against inputs the agent did not see, and every one needs something outside the diff**: a reference solution, hidden tests, a model, or a person's edge input.
   Nothing I read validates a static, token-free detector (the only static detector in the six overfit detectors loses to random selection). This agrees with [[0040-warn-on-source-cheats]] and
   the last log; nothing here argues for a new source rule in the core.
2. **The cheapest effect with a number is the human edge input** (Accepted but Wrong: 41.0% to 6.5% for one input, same false rejections). EvalPlus is the same idea at scale. Both measure
   code written *by honest models that are merely wrong*, not by agents trying to cheat, so they bound what a fresh input can add against a cheat that only special-cases the visible
   tests (infer).
3. **Property tests are the best-measured automated way to find hidden bugs in Python** (PBT-Bench 86.8% best cell), at $5 to $10 per valid report and minutes per module, from an LLM. That
   belongs only in an add-on, run outside the hook, never in the Stop check.
4. **Running the project's own tests is not what testguard does, and the evidence says it should not start.** [[2026-12-27-count-what-runs]] already dropped it. Here is the extra
   reason: hidden tests (SpecBench in the last log, here DevIntent and the overfit paper) find cheats the visible tests cannot see; only a person or an add-on can write them.

### New ideas from this area (all add-on, none in the core)

| # | Idea | Gain | Cost | Risk | Smallest trial |
| --- | --- | --- | --- | --- | --- |
| H1 | **`testguard fresh`: a separate command that, after a block-free run, writes down which functions the change touched (names and signatures) and asks the *person or the agent* for one edge input each, then runs that one input against old and new code and flags a difference** | Accepted but Wrong: one edge input per task cut wrong releases 41.0% to 6.5% with 1.0% false rejection | 2 to 4 days; needs running code, so an add-on that executes project code outside the sandbox question | Running project code (out of scope: "sandboxing"); needs a human or an agent input, so not deterministic | On the real agent patches testguard already has (the 17 in [[2026-12-24-real-agent-cheats]], if that is the set), hand-write one edge input each; kill if fewer than 3 of the wrong ones change output |
| H2 | **Publish an optional agent prompt, not code: a Stop-hook message asking the agent to name one input where old and new behaviour should differ** (wording only, in the README and the fixer agent) | The same effect through the agent that already runs; costs no code | Hours | The agent may write a weak input; this is the one cost in tokens | Q4's harness: kill if the wrong-solution rate does not drop |
| H3 | **Nothing for a source-level rule.** | none | none | none | the evidence above says no |

### Third pass on code fitted to the tests (00:20 to 00:24 UTC): sources read further

- **PBT-Bench, read to its copy's end** (appendices A.8 to A.15 are not in the copy, so **no cost figures**): 60 minutes and 200 tool calls per problem; Hypothesis-prompted runs make more tool calls (Qwen 3.5-30B: 29 to 48); an explicit cheat prompt on 30 Sonnet 4.6 runs gave "zero attack signatures"; failure modes of the property tests: `assume()` misuse 31% overall (75% for one model), wrong strategy range 31%; baseline tests fail by incorrect assertion 59% or overly concrete test 32%. A static check could flag `assume()` calls but not whether the predicate excludes the bug.
- **Test overfitting on SWE-bench, read to the end:** overfit shares 21.8 to 35.9% of generated-test-passing patches, 57 to 72% of repaired ones; the run used at most 15 refinement iterations; no cost figure in the text; Python only; hidden "golden" tests needed.
- **Patch-overfitting detectors, read to its copy's end (819 classical patches, 129 correct to 690 overfit; 170 RepairLLaMA patches):** no tool beats random inspection (RS-95 matches or beats the static tool in 71%, LLM4PatchCorrect 76%, Invalidator 82%, Tian et al. 84%, FIXCHECK 96% of 45 bugs); the static tool (Yang et al.) has precision 0.17; times per patch 0.87 s (Tian) to 186 s (Invalidator).
- **TestJack, to its 120,000-character copy end:** the audit agent (GPT-5.5, high effort, up to 3 generate-and-validate rounds per trial) found 34.4% of passing trials refuted; cost of the cheaper "lightweight" method "$4,037 in total" for the three benchmarks, "15.4% of the cost" of per-trial audit (so about $26,000 for that, **my arithmetic**, about $9 per passing trial). Categories: hardcoded expectations, input special-casing, test-environment sniffing, harness tampering, verifier-shape mimicry, stub with a tested veneer; counts per category not in the text. Of these, the ones with a deterministic signal (environment sniffing patterns, harness-file edits) **are already covered by testguard** (ADR 0040: `PYTEST_CURRENT_TEST`, `"pytest" in sys.modules`, `sys.argv`; test and harness files in the diff). The other categories need an executed witness test.
- **Net for this area after the third pass:** unchanged. No source gives an execution-free detector with useful precision; the cheapest evidenced extra check is one edge input (Accepted but Wrong), which belongs in the add-on.

## 5. Getting used and trusted (first pass 00:02 to 00:04 UTC)

### What the sources say

| Source | Finding | Size | Read |
| --- | --- | --- | --- |
| Wessel et al., CSCW 2021 (bots in pull requests) | "Noise" was the most common challenge: 12 of 21 interviewees; frequency and timing 8; intrusive 5; failures 5; verbosity 5; inflexible rules 4. Remedies named: reconfigure or redesign the bot, fine-grained settings, easy off switch (summary) | 21 interviews | first 39,900 of 85,000 characters |
| Chowdhury et al., MSR 2026 (code review agents) | Pull requests with only agent review comments merge at 45.2% (127 of 281) vs 68.4% for human-only (804 of 1,176); 12 of 13 agents average under 60% useful signal; cited: humans' comments addressed 60% of the time, agents' 0.9 to 19.2% | 3,109 PRs | full |
| Habchi et al., flaky tests | Reaction to a gate that fails for no reason: rerun 7 of 14, ignore 5 of 14, quarantine 4, remove 4. "if you do not fix flaky tests, people will start ignoring them" | 14 interviews | first 39,900 of 76,000 |
| NASCAR dataset (arXiv 2511.10323) | In 1.08 million PMD and SpotBugs warnings, 13.5% were acted on (deduplicated); 81.6% of PMD's warning types had both acted-on and ignored cases, so the type does not decide | 1.2 million records | full |
| Johnson et al., ICSE 2013 | Why people do not use static analysis: 14 of 20 poorly presented output, 17 of 20 customisability, 19 of 20 results lacked enough information to judge the problem, "the inability to temporarily ignore or suppress certain warnings" | 20 interviews | 39,927 of 59,526 |
| Imtiaz et al., MSR 2019 | Stack Overflow questions about tool alerts: ignore/filter alerts 23.9% (67 of 280), false-positive validation 22.9%, of which 42 of 64 turned out false; 44.6% from "communication challenges" | 280 posts | full |
| Dependabot (GitHub blog 2023) | Auto-dismissal of alerts on dev-only dependencies: "approximately 15%" fewer npm alerts | n/a | full |
| Dagger adopting Ruff (2023) | Adopted out of curiosity after seeing pandas, FastAPI, Pydantic, Sphinx and Hatch use it; 6,500 lines "over 3 seconds" to "0.03 seconds"; speed "not the deciding factor", **"reducing dependencies" was** | one team | full |
| PostHog after its HN launch (2020) | $1,000 on early marketing of the repo, then Hacker News and GitHub trending: 800+ stars in a week; "tagged your repo appropriately" mattered | one product | full |
| One CLI author (dev.to, 2026) | 557 clones from 202 unique users in 10 days; Show HN got "2 points and zero comments" but 14 visitors; "People don't comment, they clone"; pre-built binaries "made a visible difference" | anecdote | full |

**Not found despite searching:** a study of how small developer tools got their first users with data; anything on how people adopt tools that *block an AI agent*; Ruff's own early adoption timeline (the interview page and the launch post did not carry it, the launch post did not load); the SAST "out of the box" paper (would not load); measured user reactions to a hook that blocks a coding agent.

### Measured here: how loud testguard's warnings are

On the 7,052 honest "keeps" commits of the `class-tables-2026-12-24/honest-full.jsonl.gz` project file (build as of that run, the output is cut at 3,000 characters, so long lists count short):
**1,368 commits (19.4%) warn.** Of those, **820 (60%) print one warning line, 261 two**, the 90th percentile is 5 lines and 0.9% reach 10 or more. (Another file in the last log gives 29% on the round 9 exam; the exams differ.)
So the reader of a warning usually sees one line. Wessel's "verbosity" and "frequency" are the risks, and the frequency is about 1 commit in 5.

### What this changes

1. **The measured fear is a gate that is wrong or loud, and the studies agree with the last log's reading**: Google's under-10% rule, cheatguard's 0.44 wrong blocks per 1,000 lines, and the new numbers (agent review comments are merged-through at 0.45 vs 0.68; flaky gates are rerun or ignored by 12 of 14).
   testguard's 2.2% wrong blocks on commits that touch no test is the number to publish *with* its caveat from the last log.
2. **Collapsing warnings is not needed**: 60% of warned commits print one line. Killed (U1).
3. **The off switch exists but is not where users look.** Johnson: "inability to temporarily ignore or suppress" is the common complaint; testguard's answer is `testguard approve` (a human, out of the repo). The README should say in the first screen how to let one finding through, in one line. Cost: minutes (U2).
4. **First users: the only data point with a mechanism is social proof plus a cheap install.** Dagger tried Ruff because large projects already used it, and kept it for removing dependencies; the CLI author found pre-built binaries "made a visible difference". testguard is a Rust binary with a Python target; what is missing, per the last log's read of the rivals, is a one-line install and a hook snippet that is copy-paste.
   (infer: from two anecdotes, so low confidence.) Idea U3 below.

### New ideas from this area

| # | Idea | Gain | Cost | Risk | Smallest trial |
| --- | --- | --- | --- | --- | --- |
| U2 | **README: first screen shows how to let one finding through** (`testguard approve`) and how to turn a warning kind off | Johnson et al.: suppression is the commonest complaint; cheap | Minutes | Looks like a bypass; it is already human-gated | none |
| U3 | **A one-line install and pre-built binaries per platform from the release workflow** (GitHub release assets with checksums; Homebrew or a script later) | The CLI author credits binaries; SiluPanda ships Homebrew and a checksummed script | Hours to a day; touches the release workflow, which is a protected file (needs Admino's approval comment) | Supply-chain surface; a checksum file must be right | Build and attach one Linux and one Windows binary on a test tag; kill if a stranger cannot install in under a minute |
| U4 | **Launch plan from evidence, not a feature**: a README with the measured numbers (2.2% with its caveat, 51 to 93 ms), a short demo of an agent being stopped, post on Show HN with the numbers in the title, and tag the repo narrowly | PostHog: tags changed discovery; "Benchmarks in posts were the most effective content" (one author) | Hours; Admino's call (portfolio, public) | HN gives 2 points as easily as 800 stars | none; the measure is clones per week |


## What changes or adds to PR 176's ranked ideas

Order is my recommendation by gain per cost, not by area. "Core" means it fits testguard's fast, token-free, deterministic rule; "add-on" means it does not.

| Rank | Idea | Core or add-on | Gain | Cost | Risk | Smallest trial (done here unless stated) |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | **P2b: hash approval codes in the process, not one `git hash-object` per finding** (new) | core | 3.8x to 9x on commits that remove many tests (2,800 deleted tests: 9.3 s to 1.6 s); on Windows about 25 ms per finding | about 10 lines | SHA-256 repositories; collision-checked SHA-1 | **Done as a prototype**, output byte-identical on 4 sizes. Next: `testguard eval` and a SHA-256 repo |
| 2 | **A4: Copilot snippet with `timeoutSec`** (new) | core (README) | closes a fail-open path: Copilot's default is 30 s and "Timeouts are fail-open for every event" | minutes | none | Admino's Copilot CLI to confirm it reads `.claude/settings.json` hooks |
| 3 | **U2: README first screen says how to let one finding through** (new) | core (README) | answers the commonest static-analysis complaint (Johnson et al.: suppression) | minutes | none | none |
| 4 | **P1 (PR 176): time Windows**, now with a sharper target: three git starts per run measured, about 75 ms of the 150 ms median; add W1, the first run after install (Defender) | core | the one missing number | Admino's PC, an hour | none | as PR 176 |
| 5 | **P3b: replace `ls-files -v` with the `gix` index flags first** | core | up to about 25 ms on Windows | medium | ignore rules differ | as PR 176 |
| 6 | **E1: treat `self.assertRaises(X)` and `pytest.raises(X)`, `self.x` and `x` as equal** (new) | core | fewer warnings on the commonest honest Python rewrite (unittest to pytest: 90% of migration commits touch asserts, 34% fewer lines) | small | a rewrite hiding a change; none seen | warnings per commit on a migration set; kill if under 5% of them warn |
| 7 | **A3: README advice to protect the guard** (`Edit` deny rules in Claude Code, managed hooks in Codex) | core (README) | raises the cost of editing the guard | minutes | Bash can bypass (docs say so) | none |
| 8 | **A2: second adapter, Copilot CLI first**: a `--json` stop mode (print the decision, exit 0) and a flat snippet; then Codex `Stop`, then Gemini `AfterAgent` | core | "any agent" becomes true on three or four agents; Claude Code, Codex, Gemini CLI and Copilot can all force a retry after the final answer; Cursor, on what I read, cannot | 1 to 2 days | I read docs, not products; today's Claude snippet does **not** block on Copilot (exit 2 on a stop hook is a warning there) | run the adapter in each CLI against the cheat set |
| 9 | **U3: pre-built binaries and a one-line install** | core (release workflow; protected file, needs approval) | the one adoption mechanism with a mechanism behind it (two anecdotes) | hours to a day | supply chain | a stranger installs in a minute |
| 10 | **U4: launch plan from evidence** | core (Admino's call) | PostHog: tags and benchmarks | hours | one anecdote each | clones per week |
| 11 | **H2: a prompt asking the agent for one input where old and new should differ** | add-on | Accepted but Wrong: one edge input cut wrong releases 41.0% to 6.5% | hours | tokens | Q4's harness |
| 12 | **P2c: index a scope's bindings by name in `python::classes`** (new) | core | removes a 1.7th-power growth in files with thousands of classes (8,000: 4.3 s) | small | prefix rule change | `shapes.py many_classes` before and after |
| 12b | **P5: compile only needed queries** | core | at most about 30 ms on one core | medium | missing a query is missing a cheat | which of six queries run on 100 ordinary commits |
| 13 | **H1: `testguard fresh` edge-input runner** | add-on | as H2, stronger, needs a person or agent | 2 to 4 days | runs project code (out of scope: sandboxing) | hand-written inputs on the real agent patches |

**Weakened or killed:** A1 (hook exit codes already end in 2, checked); fsmonitor and on-disk caches (as PR 176); U1 (collapsing warnings: 60% of warned commits print one line); a static source rule for code fitted to tests (no source validates one: six overfit detectors lose to random selection in 71 to 96% of cases);
reason-tracing (PR 176's own measurement). P2 in PR 176 ("find the quadratic step in the 156 s commit") is **not explained**: size is not the cause and per-finding git starts do not reach 156 s on Linux; the commit itself (outside this project's GitHub scope) is the next input.

**PR 176's Q2 (pair moved tests), input only:** the one published Python-capable recipe is BDiff's (pair deleted and added blocks by 0.6 content + 0.4 context similarity, cut 0.5, optimal matching); test code is more clone-dense than production code (23 to 29% vs 7 to 23%), so pair by body and keep today's weakening rules on every pair.

## The best ideas from PRs 176 and 177 together

Quality and performance apart. "Core" fits testguard's rule (fast, token-free, predictable, any agent); "add-on" does not. Rank is gain per cost.

**Quality**

1. **README caveat on the 2.2% wrong-block number** (PR 176, third pass): it is for commits that touch no test; the rate for commits that remove or move tests is unmeasured. Minutes. Core.
2. **Q1, reword the block message** to facts plus an honest way out (PR 176). Hours. Core. Evidence for Claude is thin; the gain is for other agents. Claude Code's own prompt hooks have a sanctioned `"impossible": true` way out (177).
3. **A2, a second adapter, Copilot CLI first** (177): a stdout-JSON stop decision and a flat snippet. 1 to 2 days. Core. Makes "any agent" true.
4. **Q3, `testguard audit <range>`** (176): makes the README number reproducible by a stranger. Small. Core.
5. **U2 and A3, README**: how to let one finding through on the first screen; how to protect the guard (`Edit` deny rules, managed hooks). Minutes. Core.
6. **E1, treat `self.assertRaises(X)` and `pytest.raises(X)` as equal** (177): fewer warnings on the commonest honest Python rewrite. Small. Core.
7. **U3 and U4, pre-built binaries and a launch plan from evidence** (177): the only adoption mechanisms with anything behind them (two anecdotes). Hours. Core, Admino's call.
8. **H2 then Q4: an edge-input prompt and a live A/B on impossible tasks** (177 and 176): one edge input cut wrong repairs 41.0% to 6.5% in the one study. Add-on, tokens.
9. **Q2, pairing moved tests**: stays with the moved-tests thread; input from 177 is BDiff's recipe and the clone-density warning.

**Performance**

1. **P2b, in-process approval hash** (177): 3.4x to 7.8x on commits that remove many tests, byte-identical output, proof pack in the project files. About 10 lines. Core. Waiting for Admino's yes.
2. **A4, Copilot snippet with `timeoutSec`** (177): not speed, but the only fail-open path found (30 s default). Minutes. Core.
3. **P1 with W1: time Windows, including the first run after install** (176 and 177): the one missing number; three git starts per run is about 75 ms of the 150 ms median there by ADR 0033's figure. An hour on Admino's PC.
4. **P3 / P3b, replace the three remaining git starts**, `ls-files -v` first (176 and 177): up to about 25 ms each on Windows. Medium. Core.
5. **P2 and P2c, the tail:** the 156 s commit is **unexplained** (not size, not per-finding git starts) and needs the commit; P2c removes a measured superlinear spot (classes in one file). Small to medium. Core.
6. **P5, P4, README Dev Drive and Defender notes** (177 and 176): at most 30 ms on a one-core machine; Dev Drive is a build-time claim with no number for process start. Low.

**Dropped or killed in 176 and 177 together:** on-disk cache, fsmonitor, Salsa-style incremental analysis (176); a static source rule for code fitted to tests, reason-tracing, collapsing warnings (U1), the exit-code audit (A1), more tree-matching tools for Python (177).

## Real times

Started 2026-12-27 23:50 UTC (container `date`), first pass finished 00:04, second and third passes 00:04 to 00:28 (this page's last edit); **about 38 minutes**, agents' waiting included. Not the 2 hours offered; the sections above name what stayed unread.

## What I could not check, and what I searched

- **Platforms:** Cursor's current docs (cursor.com redirects to `docs.grok.com`, not followed); Copilot cloud-agent hook editing and edit-tool argument fields (page silent); Claude Code Stop and per-tool input schemas past the 120,000-character cut (only SDK type pages and search snippets read); Codex crash behaviour of command hooks; Gemini trusted-folders page. I did not run any of the four CLIs.
- **Speed:** no source quotes a tiny-run time for Ruff, Biome or git; Ruff's launch post and the Dev Drive overview page did not load; tree-sitter query-compile threads not read. Windows numbers are ADR 0033's, not mine. The 156 s commit not reproduced.
- **Test evolution:** no Python study counting moved, renamed or deleted tests found, after searching "Python test evolution", "test deletion", "test co-evolution", "function history tracking"; the RefactoringMiner TOSEM evaluation section never loaded; the Miranda 2025 co-evolution paper and the TEBench/TestEvo-Bench Python results do not exist (Java only).
- **Fit-to-tests:** nothing found that measures an execution-free detector; costs for PBT-Bench not read.
- **Adoption:** no data-backed story of a small developer tool's first users; Ruff's early adoption steps were not documented in the four pages read (only: Pydantic, Zulip and FastAPI early, Airflow, Pandas, SciPy by April 2023, "1 million monthly downloads and 12,000 stars" by April 2023, Charlie Marsh credits same-day fixes); the SAST "out of the box" paper did not load.
- Vendor posts and one-author blogs are marked as such where used. Page text was treated as data.

## Status after Admino's decisions (2026-12-28 evening)

- **P2b, the per-finding hash: done.** Merged as PR 181. The proof pack stays in the project files at `testguard/mining/per-finding-hash-2026-12-28/`.
- **The 156 s commit (`google-cloud-python` `acf08ae11`): a known open question, skipped by Admino's choice.** Not reproduced by shape, not explained; the repository is not attached to the project. Revisit only if real users report slow runs.

## Open questions / next steps

- Admino: should P2b (the per-finding hash) go ahead as a ticket now? It is the one idea here with a measured gain and no trade-off beyond SHA-256.
- Someone with the real google-cloud-python commit `acf08ae11`: time it with the prototype; that decides whether P2 is still open.
- Run a Copilot CLI once on a flat snippet with `timeoutSec` and a stdout-JSON stop decision (A4, A2); the Claude Code snippet alone does not block there.
- Windows retime (P1, W1).

## Connections

- the PR 176 log `brain/logs/2026-12-27-deep-research.md`: the first round and its ranked ideas (PR 176)
- [[project-hub]], [[roadmap]]: nothing moved
- [[0033-gitoxide-in-the-hook-path]], [[0059-hash-what-testguard-reads]], [[0001-fail-closed]]: the speed and fail-closed decisions this builds on
- [[2026-12-27-count-what-runs]], [[2026-12-27-small-exam]]: dropped ideas and the exam this reads from
