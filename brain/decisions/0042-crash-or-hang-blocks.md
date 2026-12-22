---
title: "ADR 0042: a crash or a hang blocks"
type: decision
tags: [note, agent-safety, rust]
aliases: [child process, supervisor, stack overflow]
created: 2026-12-22
updated: 2026-12-22
source: "[[2026-12-22-crash-or-hang-blocks]]"
status: seed
---

# ADR 0042: a crash or a hang blocks

## Context

[[0001-fail-closed]] covers errors testguard notices. It didn't cover testguard itself dying. A
Python test file with a 50,000-term expression overflowed the stack (the scratch pad a program
uses for nested calls, which has a fixed size). testguard then exited 134, and Claude Code only
treats exit 2 as a block, so a weakened test in the same diff got through. A hook that runs past
Claude Code's timeout (600 s by default) lets the change through as well.

The README's hook command ends in `|| { ...; exit 2; }`, which already turned a crash into a
block where a shell runs it. A config without that part had no protection, and nothing covered a
hang.

## Decision

- **testguard runs its work in a child process.** The program you start is a small parent that
  starts the same binary again as `testguard --child 540 <arguments>` and waits. If the child
  ends with one of testguard's own exit codes, the parent passes it on. Anything else (a panic, a
  stack overflow, a kill by the system when memory runs out) becomes exit 2 with a message.
- **The child stops itself after 540 seconds**, and the parent turns that into a block too.
  `approve` and `eval` have no limit: one waits for a human, the other isn't a gate.
- **Each thread in the child gets a 64 MB stack** (the usual is 8 MB on Linux and 1 MB on
  Windows for the first thread, 2 MB for the rest), so deeply nested code is checked instead of
  blocked. The system hands out only the part that's used.

Rust choices:

- **A child process, not `catch_unwind`.** `catch_unwind` is Rust's `recover()`: it catches a
  panic, but a stack overflow kills the whole process at once, in Rust as in Go, and so does a
  crash in the parser's C code. Only another process survives it.
- **`RUST_MIN_STACK`**, an environment variable Rust's standard library reads, sets the stack of
  every thread in one place, the scoped ones in `lib` and `parse` included. It doesn't reach the
  main thread, so the child does its work on a new one.
- **`writeln!` with the result dropped in the parent, not `eprintln!`**: `eprintln!` panics when
  nobody reads stderr, and a parent that panics would exit 101, which doesn't block.

## Why

- **One guard around everything, not a fix per tree walk.** Making each recursive walk safe
  leaves the next one, the C parser and running out of memory open. Think of a dead man's switch
  on a train: it doesn't need to know why the driver stopped responding.
- **540 seconds, not 60.** A big honest Python diff took over 300 s before
  [[0041-read-each-python-module-once]] ([[2026-12-21-mine-python-batch-2]]). The slowest measured
  since is 7.1 s, so the limit can probably come down later. Anything under 600 answers before
  Claude Code gives up.
- **The child keeps the time, not the parent.** If Claude Code kills the parent, the child still
  ends by itself instead of running forever.
- **`check` goes through it too**, so CI and the hooks treat the same file the same way.

## Consequences

- Every run starts one more process: about 3 ms on Linux. Windows starts processes more slowly;
  not measured there yet.
- A hook config with a `timeout` under 540 s still fails open on a slow check, and a file with
  tens of thousands of chained calls is a false block. Both are on [[blind-spots]].
- A crash in our own code now blocks honest work until it's fixed, instead of going unnoticed.

## In short

testguard now runs its check in a second process and watches it. If that process crashes or takes
more than nine minutes, the answer is "blocked", because a guard you can knock out
protects nothing.

Related: [[0001-fail-closed]], [[0014-stop-hook]], [[0019-hook-speed]].
