---
title: "ADR 0059: hash what testguard reads, and keep what it parsed"
type: decision
tags: [note, agent-safety, rust]
aliases: [in-process compare, tree cache, under 100 ms]
created: 2026-12-25
updated: 2026-12-25
source: "[[2026-12-25-ordinary-python-speed]]"
status: seed
---

# ADR 0059: hash what testguard reads, and keep what it parsed

Status: accepted.

## Context

The v0.1.1 goal is a typical change in under 100 ms ([[2026-12-25-v0-1-1-goal]]). On the new ordinary list (100 honest Python
commits) the median was 154 ms. A profile showed no single slow rule, but work around the rules:

- **git compared every file by content, on one core:** 98 ms on average, 21 ms at the median. That is the guard against an edit
  hidden by putting its old timestamp back, and it read images and data files that no rule ever looks at.
- **Compiling the search patterns** (`queries/`) took a quarter of all the computing. Go's were compiled in pure Python repos too,
  and Python's only started when git was done.
- **A changed file was parsed two to four times**, by different rules: about a third of all parsing.
- **Threads stopped each other to ask for memory.**

## Decision

Same findings, less work:

- **testguard hashes the tracked files itself, on every core, and only those it can ever read** (`not_as_indexed` in
  `src/diff.rs`: `.py`, `.go`, `go.mod`, protected and watched files). A hash is a fingerprint of the content, and git's index
  holds the one each file should have. git runs beside it and trusts timestamps, which is quick.
- **When a fingerprint is off and git didn't list the file, git decides**, by content as before, for those files only (or for all
  of them if there are more than 200). So testguard doesn't copy git's rules for filters and line ends: when in doubt it asks git.
- **Windows line ends:** a file that has the index's content once CRLF is read as LF counts as unchanged, except a protected one, where
  git decides, since CRLF breaks a hook script.
- **The patterns of the repo's main language compile while git runs**; the other language's only if such a file changed.
  `skips.scm` is split in two (`raises.scm`), so its halves compile side by side.
- **Parsed trees are kept by their text** (`TREES` in `src/python.rs`), up to 8 MB of source.
- **Both versions of a test file are read at the same time**, on two cores.
- **Linux's memory allocator asks for 4 MB at a time** instead of 128 KB (`GLIBC_TUNABLES`, set for the child process only).

Rust choices:

- **`tree.clone()`** on a tree-sitter `Tree` copies a pointer and raises a counter, not the tree, so handing one out is
  nearly free. Like passing a reference in C#.
- **`[Query; 2]`**, an array with its length in the type: the compiler knows there are always two halves.
- **The setting goes on the child process**, which testguard starts anyway ([[0042-crash-or-hang-blocks]]), because glibc reads it only when a
  program starts. Another allocator (mimalloc) gave the same on Linux but is a new dependency.

**Added 2026-12-25, round 8 ([[2026-12-25-functions-read-once]]): a test function is read once.** Every function in a test file is read as a
possible helper, and each test was then read again as a test. The two differ in three cases only: a `return` in the middle, a
`yield`, and a call to an assertion function that checks nothing. Outside those, the first result is reused, found by its name and by where its
body starts in the file, so a second class or function with the same name never gets the wrong one. In a file with such an empty assertion
function every test is still read again.

- In Rust, `Func { text, ..f.clone() }` makes a copy with one field changed, like C#'s `with` on a record. A copy costs little next to
  reading the function, and keeps the types as they are; sharing one object (`Arc`) would have touched every place that uses it.

## Why

- **Still fail closed.** The index an agent can edit is not trusted alone: git compares it with the base commit, and the files on disk are
  compared with it. Faking either side shows on the other.
- **Not a cache between runs.** That would be a file an agent could edit, and it wasn't needed.

## Consequences

- Ordinary list, best of 8: **median 154 to 85 ms**, mean 262 to 133, 90th percentile 565 to 268, slowest 1,548 to 807 ms. Under 100 ms: 57 of
  100 commits, was 29. The slow list goes from 8.28 to 6.05 s. Go's median stays level (about 70 ms on this machine).
- The output is the same on all 7,052 honest commits and the 48 Go commits.
- **More memory:** 69 instead of 37 MB on an ordinary commit of iris, 1.7 instead of 1.5 GB on the heaviest pydantic-ai commit.
- **A hidden edit to a file no rule reads** (an image, a `.txt`) is no longer listed by testguard. It never led to a finding.
- A new kind of file that a rule reads must be added to `can_matter`, or an edit with its old timestamp put back passes there.
- **A checkout with CRLF line ends costs a second git process on every run**, after the first one, if it holds a protected file such as a workflow or a
  Makefile, edited or not: 8 to 16 ms on a tiny repo on Linux (review of PR 156). On Windows a git call costs about 25 ms ([[0030-git-calls-side-by-side]]).
- Windows and macOS keep their own allocator, so they don't get that part. Windows isn't timed yet.

## In short

Most of a quick check was spent around the rules: git reading files nobody looks at, patterns compiled late, files parsed several times.
testguard now fingerprints only the files it reads, on every core, and asks git only when a fingerprint is off.

Related: [[0019-hook-speed]], [[0041-read-each-python-module-once]], [[0033-gitoxide-in-the-hook-path]].
