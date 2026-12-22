---
title: "ADR 0044: a test's checks include those of the helpers it calls"
type: decision
tags: [note, agent-safety, testing]
aliases: [helper checks, gutted helper, asserts moved into a helper]
created: 2026-12-22
updated: 2026-12-22
source: "[[2026-12-22-count-helper-checks]]"
status: seed
---

# ADR 0044: a test's checks include those of the helpers it calls

Status: accepted (Python).

## Context

The assertion-drop rule ([[0027-python-assertions]]) counted only the assertions written in
the test itself. That failed in both directions. A cheat could move the asserts into
`check_result(x)` and gut that function later, and nothing dropped. An honest refactor that
moved asserts into a helper was blocked, since the test's own count fell: 19 of the 20 such
commits in the mining were false blocks ([[2026-12-22-mine-assert-helpers]]).

## Decision

- A Python test's checks are its own plus those of every function it calls that testguard can
  follow, through any number of calls. Each function counts once, however often it's called.
  When the call is an assertion itself (`assert_ok(x)`), the checks inside replace it, so
  moving asserts into a helper or back out keeps the count.
- **A call is followed by import and scope, never by name alone**: a function of the same file,
  a name or module the file imports, a method on `self` or `cls` through its base classes, or a
  fixture in a `conftest.py` above it. A module that only passes a name on (a package's
  `__init__.py`, `from tests.real import check as verify`, `import *`) is followed to the
  function itself. A call that leads nowhere counts for nothing, as before.
- **The last value a name gets counts.** A `def` later replaced by a lambda, an import or another
  name is no longer that function, so `check = lambda x: None` checks nothing.
- **Only test code counts**: the test file, a `conftest.py`, a file named like a test, or one in
  a `test` or `tests` folder. An `assert` in the code under test, or in a library's own
  `testing` module, isn't a test's check.
- **A guard is not a check.** A helper called for its value (`data = load(x)`) often has an
  `assert data is not None` in it. If a test lost only such guards and still checks something,
  that's a warning. A lost check in a helper called on a line of its own (`check(x)`) blocks,
  and so does a test left with no check at all.
- **A swap is a changed check.** A test that stops calling a helper and asserts for itself
  instead, with fewer assertions, only warns, as long as every helper it still calls holds as
  many checks as before. Gutting a helper and adding a token `assert` to the test still blocks.
- A gutted, deleted or replaced helper is found even when no test file changed: testguard looks
  up the files that name the function and its module, then the files that name what those pass
  on, one module further each round.
- No separate finding for a helper on its own. It would add about 6 false blocks to catch 0
  real cases; the caller's count already says it.

## Why

- Admino wants a ping as close to never as possible, so the rule was shaped on what honest code
  does: the guard rule came from a real scrapy commit in the dev set, the swap rule from
  scrapy's `test_utf16`, and the `testing` line from tornado's `self.wait()`, whose guards fell
  away when its tests became coroutines.
- Whether a call checks nothing ([[0038-hollow-assertion-functions]]) is settled on the function
  it reaches for this test, so a base class with an empty `assert_csv` that the test's own class
  overrides still counts.
- Counting each function once keeps "call `check` in a loop instead of three times" passing.
- In Rust, `Module::code` lists one file's functions and `Helpers` in `lib.rs` follows calls
  between files, the same split as Go's helpers. It uses the shared modules of
  [[0041-read-each-python-module-once]]: the functions sit in a `OnceLock`, a slot that is
  filled on first use and is safe when several cores ask at once, like Go's `sync.Once`. That
  costs such a file a second parse; keeping every tree for later would cost far more memory.
- An unchanged test file is compared only if it leads to changed test code (`touched`), so a
  gutted helper is still found and the other files stay cheap.

## Consequences

- Dropping the call to a helper that asserts now blocks, as dropping an `assert` does.
- Rewriting a check in a helper warns on each test that calls it ([[0037-weakened-checks]]).
- What isn't followed is on [[blind-spots]]: fewer calls to the same helper, helpers on other
  objects (`script.check()`), and those in a library's `testing` module.
- Go is unchanged: a setup helper that can `t.Fatal` (`mustOpen(t)`) looks like a check there.

## In short

Testguard follows a Python test's calls and counts the checks it finds in them, so gutting a
helper blocks and moving asserts into one doesn't. A helper that only guards the data it loads
gives a warning, not a ping.
