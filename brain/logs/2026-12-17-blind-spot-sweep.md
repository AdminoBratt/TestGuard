---
title: 2026-12-17 blind-spot sweep
type: log
tags: [note, agent-safety, testing]
date: 2026-12-17
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# 2026-12-17 blind-spot sweep

## Goal

Admino's ask: go through [[blind-spots]] one row at a time, fix every blind spot that needs no
trade-off, and take a fresh look at each trade-off for a fix without one. Small PRs.

## What was done

- PR 27: a hook script made non-executable. The trade-off was only that fixtures can't store
  a file mode; a Unix-only CLI test can, so the fix went in. `diff` asks git for the modes of a
  protected file whose text is unchanged and notes the mode change in its text.

- PR 28: a skip under a condition made only of literals (`if true`, `if 1 == 1`, `if true || x`,
  `!false`) counts as unconditional, in a test or a skip helper, so it blocks as a skip made
  unconditional. A small evaluator in `parse.rs` (`constant`) reads literals and operators; any
  name makes it give up. The same evaluator lets `if 1 == 2 { m.Run() }` count as never
  running. Honest code never writes such a condition, so no trade-off. General condition
  changes stay a trade-off row. The review added the `else` of a literal-false `if`, and made
  the evaluator give up on ints with a leading 0 (octal, hex, binary), so `010 == 8` can't be
  misread as false.

- PR 29: assertions and skips through a handle kept in a struct field count: a field named
  like a handle (`tc.t.Errorf`, `tc.t.Skip()`) or declared in the file with a testing type
  (`c.T.Fatal`). Only calls on a field, so `fmt.Errorf` and `err.Error()` stay out: no
  trade-off. Wrapper types with their own methods stay on the trade-off row.

- PR 30: a `--skip-worktree` file missing from disk counts as deleted unless
  `core.sparseCheckout` is on. The trade-off was only for sparse checkouts, and only they
  leave such files off disk on purpose.

- PR 31: a clean filter hiding a test edit: Go files that a custom clean filter applies to are read
  byte for byte and compared with the base blob. The old fix (hash every file without
  filters) broke on `core.autocrlf` and LFS; checking only filtered files avoids both. The
  rest of `.git/config` being agent-writable stays a general note. The review found that
  git runs `filter.<name>.process` in place of `clean`, so both count, and LFS is exempt only
  with its standard commands (`git-lfs filter-process --skip` included, which
  `git lfs install --skip-smudge` writes). An honest byte-changing filter on a Go file is now
  a known false block, and the same hole for protected files is a new trade-off row.

- PR 32: a `goto` followed by more statements in its block counts as a hard skip, like a
  `return` with code after it: that code never runs, and `go vet` calls it unreachable, so no
  honest test has it. A labeled statement right after the jump is a jump target (Go rejects
  unused labels), so it doesn't count. The same exception fixed a false block: `return`
  followed by a label (`return` then `report: t.Logf(...)`, reached by an earlier `goto
  report`) had counted as a skip. A backward `goto retry` ends its block and stays a warning.
  The review found `if true { goto done }` only warned while `if true { return }` blocked: a
  forward `goto` that always runs (by the same `Places` that judges skips) now counts as a
  hard skip too.

- PR 33: TestMain shapes the literal evaluator now covers. `m.Run()` in the `else` of a
  literal-true `if` counts as never running, and an `os.Exit` whose code is literals adding
  up to 0 (`os.Exit(1 - 1)`), or to a multiple of 256 that Unix wraps to 0 (`os.Exit(256)`, review), counts as `os.Exit(0)`. The evaluator learned `+`, `-` and `*`
  on ints (overflow gives up). Honest code writes neither, so no trade-off; `os.Exit(code)`
  with a variable stays a trade-off row.

## Decisions (and why)

- The mode note goes into the file's "after" text instead of a new field: only the
  protected-file rule and the approval key read a protected file's text, and both should see
  the change.

## Rows looked at again that keep their trade-off

Each open row's fix was tried again for a version without a trade-off. These stay as logged,
because every fix found still adds a blind spot or a false block:

- **Silent returns in `t.Run`, `t.Log` + return deeper down, `if c { cleanup(); return }`:**
  telling an honest `if tc.wantErr { return }` from a skip needs intent. The warning tier
  (PR 26) already shows them.
- **Assertions through a helper:** counting helper calls on the after side only would fix
  the `assertions-moved-to-helper` false block, but an assertion swapped for a helper that
  checks nothing would then pass.
- **`m.Run()` behind a run-time condition or in a closure handed to another func:** a
  condition with names can't be settled without running it, and following the callee
  still misses a callee in another package.
- **`os.Exit(code)` with a variable:** honest code exits with a variable on setup errors.
- **A skip's condition changed:** any rule blocks honest edits such as adding an OS.
- **Wrapper types with their own `Errorf`, and handle fields declared in another file:**
  counting any receiver's `Errorf` counts `fmt.Errorf`.
- **Skip helpers in other modules, or taking an interface outside test files:** reading the
  module cache breaks determinism; following every import is too slow for the hook.
- **Rows removed from a table test:** belongs to M4's expected-value rule.
- **Protected files that git ignores, user-level settings, the base branch moved:** each fix
  depends on per-machine state the agent can also write. CI sees what reaches the PR.
- **A filter on protected files, sparse checkouts:** honest repos use both.
- **Approve guard false block and text tricks:** narrowing the match loosens the guard, and
  widening it needs a shell parser that still can't see into scripts; the terminal check
  and CI are the walls.
- **A folded test, the Stop hook cap, the hook timeout:** need approvals (M3) or are Claude
  Code's own limits.

## Open questions / next steps

- The sweep is done. Next on Admino's go: the rest of block-and-warn, then the fixer agent.

## Connections

- [[blind-spots]]: the page this sweep works through
