---
title: "ADR 0005: why Rust"
type: decision
tags: [note, agent-safety, rust]
aliases: [why rust]
created: 2026-12-14
updated: 2026-12-14
source: "[[2026-12-14-set-up-project]]"
status: seed
---

# ADR 0005: why Rust

## Context

I'm stronger in Go and C#. testguard runs on every Stop hook, so it must start fast and be
easy to install, and tree-sitter is a C library.

## Decision

Write testguard in Rust, one crate, with tree-sitter, adding clap, serde/serde_json and toml
when a feature needs them (clap waits for a second command, [[0008-deleted-test-rule]]).

## Why

- **Speed at startup.** A hook runs a fresh process every time. Rust has no runtime to warm
  up, which matters for the under-100 ms budget. Go would also be fast; C#'s startup is slower.
- **One static binary.** Easy to drop into CI or a dev machine.
- **tree-sitter is native to Rust.** Its official bindings are Rust crates, and grammars ship
  as crates too.
- **Learning goal.** This is a portfolio project, and Rust is a skill I want to show.

## Consequences

- I'm learning as I go, so code stays plain: owned `String`s and `Vec`s over clever lifetimes,
  `Result` with `?` for errors, no macros of my own. Learning notes go in `private/`.
- Each Rust-specific choice I make in a ticket gets a line in the ADR it belongs to, so I can
  defend it.

## In an interview

A hook starts a new process every time, so startup cost matters, and tree-sitter's best
bindings are Rust. It was also a deliberate way to learn Rust on a real problem.

Related: [[0004-pure-core-io-at-the-edges]], [[0006-go-first]].
