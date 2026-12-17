---
title: "ADR 0011: skips, and seeing tests the way Go does"
type: decision
tags: [note, agent-safety, rust]
aliases: [new-skip rule, skip marker rule]
created: 2026-12-14
updated: 2026-12-17
source: "[[2026-12-14-new-skip-rule]]"
status: seed
---

# ADR 0011: skips, and seeing tests the way Go does

## Context

The third M1 rule: block a change that keeps a test but makes it skip, like putting an
"out of order" sign on a test so it never runs and so never fails. The plain way is
`t.Skip(...)`, `t.Skipf(...)` or `t.SkipNow()`. The quieter ways: a helper that skips
(`needsDB(t)`), a `return` that cuts the test short, moving a skip out of its `if`, or a
`TestMain` (the function that starts a package's tests) that never starts them.

Building it turned up blind spots in all three rules, so this ticket also changed how
testguard recognizes test handles, testify and helpers. Every one, fixed or not, is on
[[blind-spots]].

## Decision

**What a skip is** (`queries/go/skips.scm`, [[0003-tree-sitter-queries-in-scm]]):

- `Skip`, `Skipf` or `SkipNow` on a test handle, or on `s.T()` in a testify suite.
  `t.Skipped()` only asks, so it isn't one.
- A call to a helper named like a skip and handed a test handle, from any package
  (`testutil.SkipIfShort(t)`).
- A call to a func or suite method in a test file of the same folder that skips, followed
  through helper chains. So `setup(t)` becomes a skip the moment `setup` gains a `t.Skip`.
- A `return` with code after it, and a bare `if <anything> { return }` straight in a test's
  body (not in a `t.Run` closure, where `if tc.wantErr { return }` is honest).
- An `if` block that logs with `t.Log` or `t.Logf` and then returns, straight in a test's
  body or in a `t.Run` closure's: how tests report a skip without `t.Skip`. Not in other
  closures (`t.Cleanup`, goroutines), where it's honest error handling (added 2026-12-17, found in
  logrus by [[0017-real-commits-in-the-dataset]]).

**The rules:**

- **New-skip:** an existing test (package + build constraints + name, [[0010-tests-per-build]])
  with more skips than before is a finding, subtests included; so is one with more skips
  outside any `if`, loop or switch (a skip made unconditional). A brand-new test may skip.
  A helper call counts as unconditional only if the helper's own skip is too, so moving
  `if windows { t.Skip() }` into `skipOnWindows(t)` isn't a finding (2026-12-17). A helper
  named like a skip that testguard can't read is still taken at its name.
- **TestMain:** a TestMain that never calls `m.Run()` on its own parameter, or can `return` or
  `os.Exit(0)` before it, is a finding when this change made it so. An `m.Run()` under
  `if false` or in a closure thrown away with `_ =` doesn't count; a return after `m.Run()`
  is honest cleanup. The new-skip rule leaves
  TestMain to this rule, so one change gets one finding.

**Seeing tests the way Go does** (`queries/go/names.scm`), for all three rules:

- A **test handle** is any `*testing.T/B/F` or `testing.TB` parameter or `var`, whatever its
  name, plus copies (`tt := t`, `var g = t`) and the usual `t`, `b`, `f`, `tb`. Calls through
  `(t)` or `testing.TB(t)` count, and a skip counts where the method is named, so a method
  value (`s := t.SkipNow`) is a skip.
- **testify** is `assert`/`require` under any import name, dot-imported, or as an object from
  `assert.New(t)`.
- A **testify suite** is a type that embeds `suite.Suite` anywhere in the folder; its `Test*`
  methods are tests named `Suite.TestX`, and `s.Equal(...)`, `s.Require()...`, `s.T().Errorf`
  count as assertions.
- An **Example**'s `// Output:` comment counts as an assertion: without it the example
  compiles but never runs.
- `//go:build linux`, `// +build linux` and a `_linux` file suffix are the **same build**
  (`parse::build_key`), fixing PR 5's text-compare false block for expressions without `||`,
  `!` or parentheses.
- `testguard check` reads the **unchanged test files in each changed folder** too, since helpers
  and suite types often live next door.

Rust choices:

- **`matches()` returns each query match as a `HashMap<String, Node>`** (capture name to node),
  so the code reads `m["name"]` instead of counting capture positions. Rust then keeps a match
  only if its captured names are real handles, testify names or suite receivers
  (`Names::real`). Like a Go `map[string]Node` per match.
- **A `HashSet<usize>` of node ids**, so a call matched two ways counts once.
- **`LazyLock` compiles the queries once per run.** Compiling them for every file took most of
  a check's time (82 ms down to 35 ms on a two-file change). It's Go's `sync.OnceValue`.
- **Helper following is a plain `loop`** that adds callers of known helpers until the set stops
  growing, settled per folder in `lib.rs` since helpers cross files.
- **`Result<Option<Parsed>, ()>`** for one version of a file: `Err` means "won't parse, already
  reported", `Ok(None)` "doesn't exist on this side".

## Why

All of it is syntax matching, so it stays deterministic with no Go toolchain. A fix went in
only where it opens no new blind spot or false block; the rest are written on [[blind-spots]]
with their trade-off. Counting (rather than matching exact calls) keeps honest edits around an
existing skip from blocking.

## Consequences

- What's still not seen, and why: [[blind-spots]].
- More code in `parse.rs`, and the assertion query carries testify's list of assertion names,
  which grows only when testify adds one.

## In an interview

testguard counts every way out of a test: skip calls, helpers that skip (by name, or by
following calls across the folder), and returns that leave code unreachable. An existing test
that gains one, or whose skip loses its condition, is blocked; new tests may skip. A TestMain
that stops reaching `m.Run()` is blocked, because it turns off a whole package. It recognizes
test handles by type, not by name, and knows testify's styles, so renaming `t` doesn't hide a
cheat.

Related: [[0001-fail-closed]].
