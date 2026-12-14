---
title: 2026-12-14 set up project
type: log
tags: [note, knowledge-management]
date: 2026-12-14
created: 2026-12-14
updated: 2026-12-14
status: seed
---

# 2026-12-14 set up project

## Goal

Set up testguard from my end-product vision: the second brain, the rules for how Claude
works here, and a roadmap worked backward from the finished product.

## What was done

- Created the repo from the `/new-project` base: `CLAUDE.md`, the brain, the brain commands,
  the checker and CI
- Interviewed me about the vision and wrote [[product-vision]], [[roadmap]], [[project-hub]]
  and [[architecture]]
- Wrote the first six ADRs in `decisions/`
- Added `decisions/`, `cheating-diffs/` and `private/` to the vault, taught the checker the
  `decision` and `case` page types, and pointed claude-obsidian at the vault with a relative
  `.claude-obsidian.json`

## Decisions (and why)

- **Go is the v0.1 language** ([[0006-go-first]]): one fixed test convention, so classifying
  files is trivial.
- **Plan pages are committed, not only `decisions/` and `cheating-diffs/`.** Keeping the
  roadmap and architecture local would hide them from cloud sessions, from the CI checks and
  from recruiters. `private/` and `.obsidian/` stay out of git.
- **A private GitHub repo now**, made public by me when it's ready to show.
- **claude-obsidian adopted on `brain/`** after I reviewed the dry run: it added 13 files and
  changed none. Its bookkeeping pages use their own schema, so the brain checker skips pages of
  `type: meta` or `overview`.
- **Every Claude session pulls first.** A SessionStart hook in `.claude/settings.json` runs
  `git pull --ff-only`, so a session on any PC starts from the latest brain. `--ff-only`
  refuses rather than merging or overwriting, and a failed pull only prints a warning.
- **claude-obsidian dropped again, the same day.** It overlaps with the `/brain-*` commands
  and the checker (two filing systems for one vault). The vault relies on obsidian-skills
  (file formats) plus the brain commands; the adopted files and the checker exception were removed.
- **Licensed MIT OR Apache-2.0**, the usual pair for Rust crates, since the repo is public.
- **Dataset and baseline (M2) come right after the MVP**, before approvals and the Action,
  so every later rule has a number to beat. This is the one change from my original order.
- The architecture choices from the vision each got an ADR: [[0001-fail-closed]],
  [[0002-approvals-outside-the-repo]], [[0003-tree-sitter-queries-in-scm]],
  [[0004-pure-core-io-at-the-edges]], [[0005-why-rust]].

Defaults Claude chose (veto any):

- Repo folder and binary name `testguard`; domain tag `agent-safety`.
- Test files: `*_test.go`; tests: `Test*`, `Benchmark*`, `Fuzz*`, `Example*` functions.
- Assertions: `t.Error*`, `t.Fatal*`, `t.Fail*`, testify `assert.*`/`require.*` calls.
- Diff base: merge base with `main`, overridable in `testguard.toml`.
- CI `tests` job runs `cargo fmt --check`, `cargo clippy -D warnings` and `cargo test` once
  `Cargo.toml` exists, plus pytest for the brain checks.
- The Python brain tests share `tests/` with Rust's integration tests; cargo only builds
  `tests/*.rs` and pytest only collects `test_*.py`, so they don't collide.
- The design-pipeline plugins and `docs/DESIGN_PIPELINE.md` were removed later the same day:
  testguard has no GUI.
- The base template's hidden files (brain commands, CI, `.claude/settings.json`) were missing
  from the skill copy, so they were taken from AI-security-lab.

## Open questions / next steps

- Next: ticket 1, the fixture harness plus the deleted-test rule (see [[roadmap]]).
- Start saving cheating diffs from my own Claude Code sessions now, for M2.
- Second language, taxonomy sources and the approval store location are open on [[project-hub]].

## Connections

- [[product-vision]]: the north star written in this session
- [[roadmap]]: the plan worked backward from it
