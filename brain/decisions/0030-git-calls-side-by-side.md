---
title: "ADR 0030: git calls side by side, big files on several cores"
type: decision
tags: [note, agent-safety, rust]
aliases: [windows hook time, parallel git calls]
created: 2026-12-20
updated: 2026-12-20
source: "[[2026-12-20-windows-hook-time]]"
status: seed
---

# ADR 0030: git calls side by side, big files on several cores

## Context

The v0.1 release plan asks for a Windows hook time under 100 ms ([[roadmap]]). On my home PC
(Windows 10, Ryzen 5 3600X, Defender on) `scripts/hook_time.py` gave a median of 306-322 ms
over the 48 full repos. A trace with `GIT_TRACE2_PERF` and timers in the code showed where
it went, for a median commit (cobra, 28 Go files read):

- **About 100 ms of git.** Nine git processes, one after another, each about 25 ms there,
  nearly all of it Windows starting the process. Started together they still queue: one
  costs 18 ms, four 32 ms, eight 62 ms, so the count matters, not only the order.
- **About 85 ms of tree-sitter.** The biggest file (a 107 KB test file) takes 59 ms alone on
  one core: 14 ms to parse, the rest five walks over its tree. One file can't be split
  across the job pool, so it was the tail of every run that has one.

## Decision

Same verdicts, less waiting (all 48 full-repo outputs and both eval reports are identical
before and after):

- **git calls that don't need each other's output run at the same time.** `rev-parse` and
  `merge-base` first, then `diff`, `config`, `ls-files -v` and (for `check`) the ignored
  protected files. Errors are still returned in the order the calls were written.
- **`git cat-file --batch` starts first**, before it's needed, so it's ready when the first
  base file is read. `<commit>:<path>` reads from the top level, so it can start in the
  current folder before `rev-parse` says where the top level is.
- **One `rev-parse` instead of three calls**: `--symbolic-full-name HEAD` gives the branch
  that `symbolic-ref` gave, and `check`'s git-state warnings now come out of `changed_files`,
  sharing its `rev-parse` (`changed_files(base, git_state)`).
- **A Go file of 32 KB or more runs its five tree walks on five threads.** Smaller files
  aren't worth the threads; the job pool keeps the other cores busy with them.

Rust choices:

- **`std::thread::scope`** again (as in [[0019-hook-speed]]): the threads borrow `root`,
  `base` and the parsed tree, and Rust knows they end before the scope does. In Go this would
  be goroutines and a `sync.WaitGroup`; here the borrow checker proves no thread outlives
  the data it reads.
- **`ScopedJoinHandle::join`** gives `Err` only if the thread panicked. A small `joined`
  function turns that into an ordinary error string for git calls, so a panic blocks like any
  other git failure (fail closed, [[0001-fail-closed]]); parse threads use `expect`, as the
  job pool already did.
- **tree-sitter's `Node` is `Send + Sync`**, so walks over one tree can run on several
  threads without copying it.

## Why

The waiting was mostly idle: git processes started one after another while the CPU did
nothing, and one big file kept a single core busy while the others had finished. Running
those at once needs no new crate, no cache and no daemon, and leaves every rule as it was.

## Consequences

- Windows full-repo hook time: **median 191 ms, slowest 361 ms**, from 306 ms and 528 ms on
  the same PC the same day. `testguard hook stop` (no git-state warnings): median 187 ms.
- **Still not under 100 ms.** What's left, for the median commit: about 100 ms until the
  files are loaded (testguard's own start, then two rounds of git processes) and about 70 ms
  of parsing. Neither alone gets under the budget, so the rest needs a bigger change, one of:
  - **fewer tree walks**: combine the Go queries, or query only the tests that changed (the
    lever [[0019-hook-speed]] named; helps Linux too), or
  - **git inside the process** (the gitoxide crate) instead of git processes, which removes
    the Windows process starts but is a large dependency and has to match git's filters,
    sparse checkout and line endings exactly.
- Real hooks may be slower than the measured number: from Command Prompt or Claude Code,
  `git` is usually Git for Windows' `cmd\git.exe`, a launcher that starts the real
  `mingw64\bin\git.exe`, about 27 ms per call instead of 18 ms. `hook_time.py` ran from Git
  Bash, which finds the real one first.

## In an interview

On Windows the hook spent most of its time waiting: nine git processes started one by one at
about 25 ms each, and one 100 KB test file kept a single core busy after the rest were done.
I traced it, started the independent git calls together, merged three calls into one, and
split a big file's tree walks over threads, all with scoped threads from the standard library.
The median went from 306 ms to 191 ms with identical output on 48 real repos, and the trace
showed exactly what is left: process starts that only in-process git removes, and parsing that
only fewer tree walks shortens.

Related: [[0019-hook-speed]], [[0004-pure-core-io-at-the-edges]].
