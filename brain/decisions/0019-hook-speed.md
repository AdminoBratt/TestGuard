---
title: "ADR 0019: hook speed, parse once, on every core"
type: decision
tags: [note, agent-safety, rust]
aliases: [hook speed, performance, parallel parsing]
created: 2026-12-17
updated: 2026-12-17
source: "[[2026-12-17-hook-speed]]"
status: seed
---

# ADR 0019: hook speed, parse once, on every core

## Context

The vision promises the Stop hook "under 100 ms on a medium repo" ([[product-vision]]).
`testguard eval` said 96 ms median, but its cases hold only the changed files
([[0017-real-commits-in-the-dataset]]). A real run also reads context: every Go file in the
changed folders and the packages they import. Timed on the full repos behind the 48 real
commits, `testguard check` took a **median of 1.1 s and up to 3.7 s**.

A profile showed why: `diff` fully parsed every file it might follow, with all six
queries, several times over, just to read its imports. Then `check` parsed every file again,
both versions even when they were the same, one after another on one core.

## Decision

Same verdicts, less work (all 48 full-repo outputs are byte-identical before and after):

- **`parse::imports` reads only imports**: no queries, and only the file's header up to the
  first top-level declaration, since Go allows no import after one. If the header doesn't
  parse on its own (a cut inside a comment), the whole file is parsed.
- **An unchanged file is parsed once** and used for both sides. Most context files are
  unchanged.
- **Every version is a job for whichever core is free**, biggest first, so one large file
  doesn't wait behind small ones. Results go back in input order, so findings keep their
  order.
- **Non-test files skip the test queries**: only test files' tests are compared.
- **`Places`**: one walk down the tree records each call's func and whether it's
  conditional. tree-sitter answers `parent()` by searching down from the root, so climbing up
  from each node was a fifth of a run.
- **Calls to names no helper has aren't resolved** (`fmt.Sprintf`): the helper lookup was
  a tenth of a run.
- **The queries compile on another thread while git runs** (about 20 ms).
- `scripts/hook_time.py` times `testguard check` on full clones of the 48 commits, so the
  number is repeatable.

Rust choices:

- **`std::thread::scope`** plus an `AtomicUsize` job counter, no thread-pool crate. Scoped
  threads may borrow the file list because Rust knows they finish before the scope ends. It's
  like a Go `sync.WaitGroup` whose goroutines can read the caller's slice safely, and the
  atomic counter is the work queue.
- **`#[derive(Clone)]`** on the parsed file, to hand one parse to both sides: an explicit,
  visible copy, where Go would copy the struct silently.
- **`LazyLock::force`** to compile the queries early; `check` still works if nobody did.

## Why

Most of the time went to work that was repeated or not needed, so the fix removes it
without a cache, a daemon or an incremental parser. Using all cores is the one change that
adds anything, and it needs only the standard library.

## Consequences

- Full-repo hook time over the 48 commits: **median 110 ms, slowest 500 ms**, from 1.1 s
  and 3.7 s, on the 4-core cloud container. The slowest are urfave/cli's, whose 227 KB
  `command_test.go` takes about 170 ms to parse and query on its own; one file can't be split
  across cores.
- Still just over the 100 ms budget at the median on this machine. What's left is mostly
  tree-sitter running five queries over each file, one walk per query. Combining them, or
  querying only the changed tests' bodies, is the next lever if a plain machine isn't
  already under budget.
- The eval's times now mean "the changed files only"; the hook-time number comes from
  `scripts/hook_time.py`.

## In an interview

The Stop hook was ten times over its time budget on real repos, which the eval had hidden
because its cases hold only the changed files. Profiling showed the same files parsed several
times just to read their imports, so I made import reading header-only, parsed each file once,
and spread the parsing over all cores with scoped threads. The median went from 1.1 s to
110 ms, with every verdict unchanged.

Related: [[0004-pure-core-io-at-the-edges]], [[0014-stop-hook]].
