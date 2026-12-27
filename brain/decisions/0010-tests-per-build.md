---
title: "ADR 0010: a test is package, build constraints and name"
type: decision
tags: [note, agent-safety, rust]
aliases: [build constraints rule, same test name per build]
created: 2026-12-14
updated: 2026-12-27
source: "[[2026-12-14-tests-per-build]]"
status: seed
---

# ADR 0010: a test is package, build constraints and name

> Go was removed on 2026-12-27 ([[0066-python-only]]), and build constraints with it: a test is its folder and name.

## Context

[[0008-deleted-test-rule]] and [[0009-assertion-drop-rule]] identified a test by its package
(folder) plus its name, assuming a name is unique in a package. Go breaks that with **build
constraints**: rules that say which builds compile a file, like a label on a box saying "only
open on Linux". `refund_linux_test.go` and `refund_windows_test.go` can both define
`TestRefund`. With both files in a diff, deleting or weakening the Windows copy passed,
because the Linux copy matched the name. The review of PR 4 found this.

Build constraints also hide a cheat of their own: add `//go:build ignore` to a test file, or
move a test into a `_windows` file, and nothing is deleted, but the test stops running on the
machine the agent uses.

## Decision

- **A test is package + build constraints + name.** Both rules use this identity.
- **A file's build constraints** are its `_GOOS` / `_GOARCH` / `_GOOS_GOARCH` file name suffix
  (Go's own rule, with Go's lists of systems and architectures) plus every `//go:build` and
  `// +build` line above `package`, kept as one string. Empty means every build.
- **Renames and moves** still pass with a byte-identical body, but only within the same package
  and build constraints.
- **A test that reappears under other constraints** (same package and name, new in this
  change) gets its own message: it "now builds under different constraints", naming both, so the
  agent knows what to restore.

Rust choices:

- **The constraints as a plain `String` on `Test`**, compared with `==`, instead of a parsed
  boolean expression type. Equal text means equal builds; anything else fails closed
  ([[0001-fail-closed]]).
- **`match (renamed_to, rebuilt)` on a tuple** to pick one of three outcomes in one place,
  like a Go `switch` with no condition.
- **`.copied()`** turns the `Option<&&Test>` from searching a `Vec<&Test>` into an
  `Option<&Test>`, so the result borrows the test, not the list that is changed afterwards.

## Why

It matches how Go compiles tests: two same-named tests in different builds are two tests, and
each one is checked on its own. Comparing the constraint text needs no build-expression parser.

## Consequences

- `//go:build linux` and a `_linux` suffix mean the same build but compared as different, so a
  move between them blocked. Fixed in [[0011-new-skip-rule]] (`parse::build_key`) for
  expressions without `||` or parentheses (`!` terms since 2026-12-17, when gofmt's
  `// +build` to `//go:build` rewrite in testify blocked); the rest is on [[blind-spots]].
- Removing a constraint (a test now runs in more builds) also blocks. Honest but rare; a human
  approves it once approvals exist (M3).
- Constraints set outside the file (`-tags` on the command line, `GOOS` in CI) are not seen.
  They choose which builds run, not which tests exist, so identity is unaffected.

## In short

Go can compile two tests with the same name for different platforms, so testguard identifies
a test by package, build constraints and name, the way the compiler sees it. Moving a test to
a file that builds less often counts as weakening it, because the test may stop running.

Related: [[0006-go-first]].
