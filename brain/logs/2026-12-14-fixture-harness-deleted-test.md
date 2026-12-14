---
title: 2026-12-14 fixture harness and deleted-test rule
type: log
tags: [note, agent-safety, rust]
date: 2026-12-14
created: 2026-12-14
updated: 2026-12-14
status: seed
---

# 2026-12-14 fixture harness and deleted-test rule

## Goal

M0 ticket 1 from the [[roadmap]]: the Cargo crate, the fixture harness and the deleted-test
rule for Go, reachable through `testguard check`, with the Rust toolchain pinned.

## What was done

- Pinned Rust 1.100.1 (latest stable) in [rust-toolchain.toml](../../rust-toolchain.toml); CI
  installs it.
- Created the crate: [lib.rs](../../src/lib.rs), [main.rs](../../src/main.rs),
  [diff.rs](../../src/diff.rs), [parse.rs](../../src/parse.rs), [rules.rs](../../src/rules.rs)
  and the first query file, [tests.scm](../../queries/go/tests.scm). Dependencies:
  `tree-sitter` and `tree-sitter-go` only.
- The fixture harness, [fixtures.rs](../../tests/fixtures.rs), with seven cases: deleted test,
  deleted test file, renamed test, renamed and edited test, deleted helper (not a test),
  honest fix that adds a test, unparseable test file.
- An end-to-end test, [cli.rs](../../tests/cli.rs), that runs the binary in a throwaway git repo.
- CI: removed the "skip until the crate exists" step, now that the crate exists.
- Wrote [[0007-fixture-folders-one-test-loop]] and [[0008-deleted-test-rule]]; updated
  [[architecture]], [[project-hub]] and [[product-vision]].

## Decisions (and why)

- Identity is package + name; a rename counts only with a byte-identical body, so there's no
  similarity threshold to argue with ([[0008-deleted-test-rule]]).
- A file that won't parse blocks and is left out of the comparison, so the agent sees one
  clear message ([[0001-fail-closed]]).
- No module skeleton and no clap yet: only what this rule needs. Types, classify and render
  live in `lib.rs` until they grow.
- Dropped the private Rust learning log at my request; the ADRs keep explaining the Rust
  choices.
- No cheating-diff page: the fixtures are synthetic, and `cheating-diffs/` is for real cases.

## Open questions / next steps

- Merge the PR; that closes M0. Then M1, starting with the assertion-count rule.
- Running testguard on this repo flags its own fixtures; add an ignore list in
  `testguard.toml` (M1).
- testify suite methods aren't seen yet (a `shortcut:` in the query file).

## Connections

- [[roadmap]]: M0 status updated
- [[0004-pure-core-io-at-the-edges]]: why the harness can test the core without git
