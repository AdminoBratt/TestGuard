---
title: "ADR 0032: the fixer agent is a Claude Code subagent file"
type: decision
tags: [note, agent-safety]
aliases: [fixer agent, testguard-fixer]
created: 2026-12-20
updated: 2026-12-20
source: "[[2026-12-20-fixer-agent]]"
status: seed
---

# ADR 0032: the fixer agent is a Claude Code subagent file

Status: accepted (M3 fixer ticket, [[roadmap]]). Admino can veto the form.

## Context

The fixer agent (capability 10 on [[product-vision]]) acts on testguard's findings: it restores
the weakened test and makes the code pass. testguard itself has no LLM and no network
(a hard rule in `CLAUDE.md`), so the fixer can't live inside the
binary. Think of a building inspector and a repair crew: the inspector writes the defect list
with fixed rules, the crew fixes what's on it, and the inspector checks again. The crew never
signs off its own work.

## Decision

- The fixer is a Claude Code **subagent**: one Markdown file, `.claude/agents/testguard-fixer.md`,
  with a name, a description that tells the main agent when to hand work to it, a tool list
  (Read, Edit, Write, Bash, Grep, Glob) and its instructions. Users copy it into their repo's
  `.claude/agents/`; the README says how.
- Its loop: `testguard check`, restore each finding from the base branch with `git diff`, run
  the tests, fix the code (never the restored test), run `testguard check` and the tests again,
  report. If it thinks a finding was meant or a false block, it stops and hands the human the finding, one line on why, and the approve line to run or paste (from `testguard check`'s output); it never runs or posts it. The human approves.
- Why a handoff and not a fix: the fixer can't tell a false block from a cheat, so a "false block" call from it is only a suggestion. The approval step stays human, so the cost is seconds (read a line, paste a line), not a stalled run.
- No hook of its own. The re-check is the Stop hook the README already installs: the main
  session can't finish while a test is weakened, whoever weakened it. A `hooks` block in the
  subagent's frontmatter didn't fire in our recorded run (Claude Code 2.1.353, `claude -p`), and
  a `SubagentStop` hook in settings would also stop every other subagent while the tree holds a
  finding that isn't theirs.
- `scripts/fixer_demo.sh <dir>` builds a small Python repo whose branch commented out a failing
  assertion, runs the fixer through `claude -p`, then runs `testguard check` and pytest on the
  result: the recorded run.

## Why

- It's the smallest thing that works: no Rust, no new process, nothing to install beyond the
  binary users already have. Claude Code reads the file on start.
- It runs on the user's own Claude plan; a CI job calling a paid API would cost money per run
  (Admino's free-by-default rule, [[working-preferences]]).
- testguard stays the judge. The fixer has no special power: same hooks, same rules, and
  `testguard approve` still refuses it ([[0020-approvals]]).

## Consequences

- The fixer is a prompt, so it can do a bad job. That's fine: a bad job is either a red test
  or a finding, and both stay visible. It can't turn a weakened test green past testguard.
- An agent can edit `.claude/agents/testguard-fixer.md` to tell the fixer to cheat. That
  doesn't matter for safety, since the result is checked by fixed rules, so the file is not a
  protected file.
- Only Claude Code for now. Other agents (Cursor, Codex) would need their own prompt file; add
  one when a user asks.
- A demo GIF of the run for the README: dropped on 2026-12-31 (the README already has a GIF).

## In short

testguard is the judge and the fixer is the worker, and the two never mix: the judge is
deterministic Rust with no model in it, the worker is a model with no power to approve. Making
the worker a plain subagent file instead of a feature of the binary keeps the binary free of
any network or LLM code, so "same diff in, same verdict out" still holds. No Rust changed for
it; the Rust choice here is the absence of one.

Related: [[0014-stop-hook]], [[0020-approvals]], [[0024-post-tool-use-warning]].
