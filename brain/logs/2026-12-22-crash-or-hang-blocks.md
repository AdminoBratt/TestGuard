---
title: 2026-12-22 a crash or hang blocks
type: log
tags: [note, agent-safety]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 a crash or hang blocks

## Goal

The review of PR 102 found that a test file with a 50,000-term expression crashes testguard with
exit 134, which Claude Code doesn't treat as a block. Make every way testguard can die end in a
block, without blocking honest files or slowing the normal run.

## What was done

- Reproduced on `main`: a 50,000-deep `+` chain, string chain, parentheses, lists, calls, method
  chain or `not` in a Python test overflows the stack.
- `src/main.rs`: the work runs in a child process with 64 MB stacks and a 540 s limit; a crash or
  a timeout is exit 2 ([[0042-crash-or-hang-blocks]]).
- Swept 13 shapes in Go and Python at 5,000 and 50,000 levels. All 13 give the right verdict at
  5,000. At 50,000 most do too; chained and nested calls are too slow and end at the time limit.
- Tests in `tests/cli.rs`: a stack overflow in the Stop and PostToolUse hooks, a panic with stderr
  closed, a hang, and a 50,000-deep honest file that passes until a test next to it is weakened.
- Measured in the cloud container: 3 ms more per run (2.7 to 6.0 ms on the smallest hook).
- README: keep the hook's default timeout.

## Decisions (and why)

- All in [[0042-crash-or-hang-blocks]].

## Open questions / next steps

- Lower the 540 s limit, now that [[0041-read-each-python-module-once]] made big repos fast; time slow
  Windows machines first.
- Measure the extra process on my home PC; each git call costs about 25 ms there.
- Two rows on [[blind-spots]]: a config `timeout` under 540 s, and files with tens of thousands
  of chained calls.

## Connections

- [[0042-crash-or-hang-blocks]]: the decision
- [[0001-fail-closed]]: the rule this completes
- [[0014-stop-hook]]: the hook whose exit codes matter
