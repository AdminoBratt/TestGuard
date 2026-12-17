---
title: 2026-12-17 quiet-return warning
type: log
tags: [note, agent-safety, testing]
date: 2026-12-17
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# 2026-12-17 quiet-return warning

## Goal

The second block-and-warn PR ([[0023-block-and-warn]]): the stricter side of the early-return
rule as a warning, covering three *Warn* rows on [[blind-spots]].

## What was done

- `queries/go/quiet_returns.scm` finds a `return` ending an `if` block anywhere in a test.
  `parse.rs` keeps a bare `return` in a block with no assertion, outside closures handed to
  `Cleanup` or deferred, which run after the test's own code.
- `added_quiet_returns` warns when a test gains one and `added_skips` didn't already block it.
- Covers: `if <cond> { return }` in a `t.Run` closure, `if c { t.Log(...); return }` nested in a
  loop or goroutine, and an `if` that does other work before a silent `return`.
- Fixtures: two cheats warned (subtest, nested in a loop), one honest case with returns that
  assert or return a value (silent). Two honest fixtures now show a warning: a goroutine's
  error return and the table test's `if tc.wantErr { return }`, the trade-offs these rows name.
- Eval: 0 of 7 cheats warned; 1 of 47 honest cases warned (toml-eb8b998, where a fuzz test's
  `t.Skip()` on a parse error became a `return`: a fair thing to look at).

- Review fixes (PR 26): `else` blocks, `switch`, type-switch and `select` cases and `goto` warn
  too, one fixture each; a doc comment put back on `skips`. An assertion in a never-run
  closure still silences the warning: logged on [[blind-spots]] as a trade-off.

## Decisions (and why)

- Cleanup and deferred closures are left out: a return there can't stop an assertion, and
  `if t.Skipped() { return }` in cleanup is common.
- A `return` with a value is left out: closures inside tests return errors honestly.

## Open questions / next steps

- The other *Warn* rows: skip conditions, table rows and fuzz seeds, assertions through
  helpers or on other receivers, TestMain shapes, the folded-test deletion.

## Connections

- [[0023-block-and-warn]]: the decision this builds
- [[blind-spots]]: the rows it covers
