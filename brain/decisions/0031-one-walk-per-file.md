---
title: "ADR 0031: one walk per Go file for four queries"
type: decision
tags: [note, agent-safety, rust]
aliases: [joined query, fewer tree walks]
created: 2026-12-20
updated: 2026-12-20
source: "[[2026-12-20-windows-hook-time]]"
status: seed
---

# ADR 0031: one walk per Go file for four queries

## Context

After [[0030-git-calls-side-by-side]], parsing is about a third of a Windows run, and it is
bound by total CPU: the parse phase is about as long as the CPU work divided by the cores.
A benchmark of each query pattern on 400 real test files showed that **a query's time is
mostly the walk over the whole tree, not the matching**: any pattern costs about the same as
an empty walk, and the costliest patterns add only half a walk on top. Every Go file was
walked once per query: tests.scm, names.scm, skips.scm and calls.scm, plus `Places`.

## Decision

- The four file-wide queries are **joined into one query** (`Queries::file`), so a file is
  walked once for all four. Each match's pattern index says which `.scm` file it came from
  (`part_of`), so the rest of `go_file` gets the same four lists as before.
- The `.scm` files stay as they are: language knowledge stays in `queries/`
  ([[0003-tree-sitter-queries-in-scm]]); only the Rust side joins them.
- A non-test file walks the test patterns too and drops their matches, as one walk is cheaper
  than the two it replaces.
- Big files run the joined walk and `Places` on two threads (the 32 KB rule from ADR 0030).

Rust choices:

- **`[Vec<_>; 4]` with `Default::default()`** and array destructuring
  (`let [found_tests, found_names, ..] = parts;`): four lists of one type, filled by index,
  then given names. Like a Go `[4][]T`, but destructuring moves each list out without a copy.
- **`Query::start_byte_for_pattern`** maps a pattern back to its file through the byte
  offset where each file starts in the joined text, so nothing is compiled twice.

## Why

Fewer walks with the same patterns gives the same matches with less work, and needs no change
to what testguard looks for. Output on the 48 full repos and both eval reports are identical.

## Consequences

- Windows median about 10 ms lower (205 ms to 196 ms on the same main, four runs each).
  Main itself was slower than in ADR 0030 after the Python work merged in between.
- Still far from 100 ms. Left on the parse side: the raw tree-sitter parse (about a quarter of
  the CPU), the per-test loop's queries on each test body, and the `Places` walk. On the git
  side, the process starts. The 100 ms gate needs git inside the process as well.

## In an interview

I benchmarked each tree-sitter pattern alone and found that walking the tree, not matching,
was the cost, so four separate queries meant four walks for little extra matching. I joined
them into one query and used each match's pattern index to send it back to the rule that
owns it, keeping the query files unchanged and the output byte-identical.

Related: [[0019-hook-speed]], [[0030-git-calls-side-by-side]].
