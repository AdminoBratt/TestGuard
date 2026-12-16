---
title: "ADR 0008: how the deleted-test rule decides"
type: decision
tags: [note, agent-safety, rust]
aliases: [deleted-test rule]
created: 2026-12-14
updated: 2026-12-16
source: "[[2026-12-14-fixture-harness-deleted-test]]"
status: seed
---

# ADR 0008: how the deleted-test rule decides

## Context

The first rule: block a change that deletes a Go test. The hard parts are telling a deletion
from a rename or a move, and what to do with a file that won't parse.

## Decision

- **A test is** a top-level `func` named `Test*`, `Benchmark*`, `Fuzz*` or `Example*` where
  the next letter isn't lowercase (the names `go test` runs). The pattern lives in
  `queries/go/tests.scm` ([[0003-tree-sitter-queries-in-scm]]).
- **A test's identity** is its package (the folder) plus its name, so moving a test to another
  file in the same folder is not a deletion. Build constraints were added to the identity
  later ([[0010-tests-per-build]]).
- **A rename is allowed only if the body is byte-for-byte the same.** Each new test can excuse
  one missing test. A rename that also changes the body is reported as a deletion: the
  checks inside it may be weaker, and a human must look.
- **A file that won't parse is blocked** and left out of the comparison, so the agent sees one
  clear message instead of "every test was deleted" ([[0001-fail-closed]]).
- **`testguard check [<base>]`** reads git itself. git renames are turned off
  (`--no-renames`), so this rule alone decides what counts as a rename. Exit 0 = clean,
  1 = findings, 2 = error. An error blocks, like a finding.

Rust choices:

- **`std::env::args` and a `match` on a slice** instead of clap, for one command. clap comes
  when `approve` arrives with its flags, replacing ADR 0005's "clap from day one". `hook stop` still
  fit the `match` ([[0014-stop-hook]]).
- **`Result<_, String>` with `?`** for errors: the message is all that's needed, and `?`
  passes it up like Go's `if err != nil { return err }` in one character.
- **`Option<String>` for a file's before and after**: `None` means "the file didn't exist on
  that side", which the type system forces every caller to handle, unlike a `null`.

## Why

Identity by package matches how Go itself sees tests. Exact-body renames have no false
blocks and can't be gamed: if the body is the same, the same checks still run. Anything
fuzzier (similar bodies) would need a threshold, which is a guess.

## Consequences

- A rename plus a small edit blocks until a human approves (M3). The M2 dataset will show
  how often that bites.
- testify suite methods (`func (s *Suite) TestX`) weren't seen at first; they are since
  [[0011-new-skip-rule]]. The live list of gaps is [[blind-spots]].
- A test file whose base version doesn't parse also blocks, even though the agent can't fix
  the base. Rare, and a human should look anyway.

## In an interview

A test is identified the way Go identifies it, package plus name, and a rename only counts
if the body is identical, so there's no similarity threshold to argue with. Unparseable
files block, because a guard that can't read the code shouldn't wave it through.

Related: [[0007-fixture-folders-one-test-loop]], [[0006-go-first]].
