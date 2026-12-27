---
title: "ADR 0018: the Go grammar is vendored with a patch for Go 1.26"
type: decision
tags: [note, agent-safety, rust]
aliases: [vendored grammar, new(value), tree-sitter-go patch]
created: 2026-12-17
updated: 2026-12-27
source: "[[2026-12-17-real-commits-dataset]]"
status: seed
---

# ADR 0018: the Go grammar is vendored with a patch for Go 1.26

> Replaced on 2026-12-27 by [[0066-python-only]]: Go was removed, and the vendored grammar with it.

## Context

Go 1.26 lets `new` take a value: `new(1)`, `new(time.Now())`. tree-sitter-go 0.25.0, the
newest release on crates.io, only knows `new(Type)`, so it reports a syntax error, and
testguard blocks any changed file with one ([[0001-fail-closed]]). In the real commits of
[[0017-real-commits-in-the-dataset]], 7 of 48 were blocked this way: urfave/cli and go-cmp
already use it. Upstream has had no release since 2025-08; a pull request with the fix
(tree-sitter-go #202) is open, not merged.

## Decision

- **Vendor the grammar crate** in `vendor/tree-sitter-go/` (tree-sitter-go 0.25.0, MIT, its
  licence kept), used as a path dependency.
- **The patch is two lines in `grammar.js`**, the same as upstream's open pull request: the
  first argument of `new` and `make` may be a type or an expression, and the type wins when
  both fit, so `new(int)` and `new(T)` parse as before.
- **We generate `src/parser.c` ourselves** with tree-sitter CLI 0.25.8, the version that made
  the released one. Generating the unpatched grammar gives a byte-identical `parser.c`, so the
  vendored file is exactly what the reviewed `grammar.js` produces, not someone else's
  generated C.
- **Back to crates.io** once a release has the fix: delete `vendor/` and restore the version
  in `Cargo.toml`.

To regenerate: `npm install tree-sitter-cli@0.25.8`, then `tree-sitter generate` in
`vendor/tree-sitter-go/`.

Rust choice: **a path dependency, not a `[patch.crates-io]` section or a git dependency.**
A path makes it plain in `Cargo.toml` that this crate is ours for now, and it builds offline
from the repo. A git dependency on the open pull request would compile C code from an
unmerged branch that nobody here generated. Like referencing a local project instead of a
NuGet package in C#, or a `replace` directive to a folder in `go.mod`.

## Why

Relaxing fail closed for syntax errors would let a file tree-sitter can't read pass, which
is the opening [[0001-fail-closed]] exists to close. Fixing the grammar keeps the rule and
removes the false block. Generating the C ourselves keeps the supply chain to things we can
read: a two-line grammar change and a pinned generator.

## Consequences

- 2 MB of vendored code, most of it generated `parser.c`; reviews skip it and read the
  `grammar.js` change.
- Grammar fixes upstream don't reach us until we update or drop the vendored copy.
- Other Go syntax tree-sitter-go doesn't know still blocks. The dataset will show it.

## In short

The Go parser didn't know a Go 1.26 feature, so testguard blocked valid code. Instead of
loosening the rule that unreadable files block, I vendored the grammar with a two-line fix
and regenerated the parser myself, after checking that the generator reproduces the official
release byte for byte.

Related: [[0003-tree-sitter-queries-in-scm]], [[0006-go-first]].
