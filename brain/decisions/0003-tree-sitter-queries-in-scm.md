---
title: "ADR 0003: language knowledge in tree-sitter query files"
type: decision
tags: [note, agent-safety]
aliases: [tree-sitter queries, scm queries]
created: 2026-12-14
updated: 2026-12-14
source: "[[2026-12-14-set-up-project]]"
status: seed
---

# ADR 0003: language knowledge in tree-sitter query files

## Context

testguard has to know, per language, what a test is, what an assertion is and what a skip
looks like. That knowledge could live in Rust code or in data.

## Decision

Use tree-sitter to parse, and put the language knowledge in query files, `queries/go/*.scm`.
Rust code runs the queries and counts the captures; it doesn't know Go.

## Why

tree-sitter is a parser library used by editors (GitHub, Neovim, Zed) that turns code into a
syntax tree, a family tree of the code's parts. A query file is a pattern over that tree, a
bit like a CSS selector for code: "a function whose name starts with `Test` in a `_test.go`
file". Keeping these as data means adding a language is mostly writing patterns, not Rust,
and the patterns can be read and reviewed on their own. Regexes would be fooled by comments
and strings; a real parser isn't.

## Consequences

- One grammar crate per language (`tree-sitter-go` first).
- Queries are loaded with `include_str!` so the binary stays a single file.
- No `Language` trait until the second language arrives ([[0004-pure-core-io-at-the-edges]]).

## In an interview

I parse code with a real parser, not regexes, and keep each language's rules as tree-sitter
query files, so supporting a new language is mostly data.

Related: [[0001-fail-closed]] (what happens when the parser fails), [[architecture]].
