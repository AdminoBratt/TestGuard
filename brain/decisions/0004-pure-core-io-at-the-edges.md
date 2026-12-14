---
title: "ADR 0004: pure core, I/O at the edges"
type: decision
tags: [note, agent-safety]
aliases: [pure core, functional core imperative shell]
created: 2026-12-14
updated: 2026-12-14
source: "[[2026-12-14-set-up-project]]"
status: seed
---

# ADR 0004: pure core, I/O at the edges

## Context

testguard reads git, files, stdin and an approval store, and writes to stderr and an exit
code. The interesting logic, the rules, is in the middle.

## Decision

One crate, plain modules. Only `main`, `diff`, `approve` and `render` do I/O. `classify`,
`parse` and `rules` are pure functions: same input, same output, no disk, no git. No
workspace, daemon, plugin system or traits until a real need appears.

## Why

A pure function is like a calculator: you can test it by typing numbers, without plugging
anything in. That makes the fixture suite trivial (folder in, `expected.txt` out) and keeps
the rules deterministic, which is the product's whole promise. In Rust, it also keeps
ownership simple: the core takes borrowed `&str` contents and returns owned `Vec<Finding>`,
with no lifetimes leaking into the I/O code.

## Consequences

- Fixtures test everything except the git and terminal edges, which get a few integration tests.
- When the second language arrives, a `Language` trait is introduced then, around two real
  users, not guessed now.

## In an interview

The rules are pure functions, so they're deterministic and tested with plain fixture folders;
git and the terminal are pushed to the edges.

Related: [[0003-tree-sitter-queries-in-scm]], [[0005-why-rust]], [[architecture]].
