---
title: "testguard architecture"
type: map
tags: [note, agent-safety]
aliases: [architecture, system design]
created: 2026-12-14
updated: 2026-12-14
status: seed
---

# testguard architecture

The mental model of the whole system: its main parts, what each one is responsible for, and
how they fit together. It is kept current automatically: any change that adds, removes or
rewires a part updates this page in the same commit (rule in the repo's `CLAUDE.md`). For
status and decisions see [[project-hub]].

Everything under "planned" doesn't exist yet; M0 builds the first slice of it.

## The picture

One binary, one crate. Think of it as an assembly line: raw input comes in one end, each
station does one job, and only the first and last stations touch the outside world
([[0004-pure-core-io-at-the-edges]]).

```mermaid
flowchart LR
  agent([Claude Code hook<br/>or CI]) -->|stdin JSON / CLI args| main
  subgraph edges [I/O at the edges]
    main["main<br/>clap: check, hook, approve"]
    diff["diff<br/>shells out to git"]
    approve["approve<br/>store outside the repo"]
    render["render<br/>stderr + exit 2, text + exit 1, --json"]
  end
  subgraph core [pure core]
    classify["classify<br/>test, snapshot, protected, other"]
    parse["parse<br/>tree-sitter + queries/*.scm"]
    rules["rules<br/>pure functions"]
  end
  main --> diff --> classify --> parse --> rules --> approve --> render
  render -->|block or pass| agent
  brain["Second brain<br/>brain/ + CLAUDE.md"] -. context for every Claude session .-> agent
```

## The parts

| Part | Where | What it does | Talks to |
| --- | --- | --- | --- |
| Second brain | `brain/`, `CLAUDE.md`, `.claude/commands/` | Knowledge and project memory, so every Claude session starts with the full picture | Claude sessions, me in Obsidian |
| Brain checker | `scripts/check_brain.py` | Checks every brain page against the conventions; runs in CI | `brain/` |
| CLI entry (planned) | `src/main.rs` | Parses `check`, `hook <event>`, `approve` with clap; reads hook stdin JSON | everything below |
| Model (planned) | `src/model.rs` | The shared types: changed file, test, finding | all modules |
| Config (planned) | `src/config.rs` | Reads `testguard.toml` (base branch, protected paths) | main |
| Diff (planned) | `src/diff.rs` | Runs `git` to list changed files and read old and new contents | git |
| Classify (planned) | `src/classify.rs` | Sorts paths into test, snapshot, protected config, other | rules |
| Parse (planned) | `src/parse.rs` | Parses old and new test files with tree-sitter, runs the queries | `queries/` |
| Language queries (planned) | `queries/` | tree-sitter query files (`.scm`) per language: what a test, an assertion, a skip look like | parse |
| Rules (planned) | `src/rules.rs` | Pure functions from old and new parsed files to findings | model |
| Approve (planned) | `src/approve.rs` | Stores and filters human approvals, keyed by a hash of the finding, outside the repo | the user's data dir |
| Render (planned) | `src/render.rs` | Hook: stderr + exit 2. CI: text + exit 1. `--json` | stdout, stderr |
| Fixtures (planned) | `tests/fixtures/<case>/{before,after,expected.txt}` | One folder per case; one test loops over all of them | the crate |
| CI | `.github/workflows/` | `tests` (cargo + pytest), `pr-rules`, `security-scans` | GitHub |

## Boundaries that matter

- **The agent can't approve its own changes.** Approvals live outside the repo, keyed by a
  hash of the exact finding, and the PreToolUse hook blocks `testguard approve` from the
  agent ([[0002-approvals-outside-the-repo]]).
- **The guard's own config is protected.** Edits to `.claude/settings*.json`, `testguard.toml`,
  test-runner config and `.github/workflows/` are findings, so the agent can't switch the guard off.
- **Fail closed.** An unparseable test file blocks ([[0001-fail-closed]]).
- **No network, no LLM.** testguard reads the repo and git, nothing else. Same input, same output.
- **Only `diff` and `approve` touch the disk; only `main` and `render` touch the terminal.**
  The core is pure and tested through fixtures.
- **CI is the backstop the agent can't touch.** It runs from the PR, not from the agent's session.

## How one run flows

Planned, for the Stop hook:

1. The agent says it's done; Claude Code runs `testguard hook stop` with JSON on stdin.
2. `diff` asks git for files changed since the merge base with the base branch.
3. `classify` keeps test files, snapshots and protected files; everything else is ignored.
4. `parse` reads old and new versions of each changed test file with tree-sitter and the
   Go queries. A parse error becomes a blocking finding.
5. `rules` compares old and new: deleted tests, fewer assertions, new skips, touched
   protected files.
6. `approve` drops findings a human approved.
7. `render` prints what was weakened and what to do on stderr and exits 2, which sends the
   agent back to work. No findings: exit 0.

## Logs

- [[2026-12-14-set-up-project]]: the first sketch
