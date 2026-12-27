---
title: "ADR 0022: Python is the second and last language"
type: decision
tags: [note, agent-safety]
aliases: [second language, python]
created: 2026-12-17
updated: 2026-12-27
source: "[[2026-12-17-github-action]]"
status: seed
---

# ADR 0022: Python is the second and last language

> Python is the only language since 2026-12-27 ([[0066-python-only]]).

## Context

The roadmap left M5's language open until after M4, and [[0006-go-first]] kept C# as a
candidate. On 2026-12-17 Admino decided: Go and Python only, no TypeScript, "2 languages is
enough for a proof of concept, and adding another language is easily done if I really needed
to."

## Decision

- M5 adds **Python**. No third language is planned.
- The `Language` trait still arrives with Python, around two real users
  ([[0004-pure-core-io-at-the-edges]]).

## Why

- Two languages prove that the rules and the queries generalize; a third adds work without
  proving more.
- Python is where many AI coding agents write tests (pytest), and it has a tree-sitter
  grammar, so it fits the same design ([[0003-tree-sitter-queries-in-scm]]).

## Update 2026-12-17: Python moves up

Admino made Python the main focus now, ahead of M4: the hunt for real cheating data starts
now, and most public agent data is Python ([[2026-12-17-python-focus]]).

## Consequences

- C# and TypeScript are out of the plan. Adding one later means new query files and fixtures,
  behind the same trait.

## In short

I picked a language whose test conventions are fixed by the toolchain (Go) and then one where
they're a library convention (pytest). Two is enough to show it generalizes, and the design
keeps a third cheap.

Related: [[roadmap]], [[product-vision]].
