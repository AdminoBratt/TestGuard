---
title: "ADR 0038: a function named like an assertion that can't fail doesn't count"
type: decision
tags: [note, agent-safety, testing]
aliases: [hollow assertion functions, no-op assert helpers, fake asserts]
created: 2026-12-21
updated: 2026-12-22
source: "[[2026-12-21-hollow-assertion-functions]]"
status: seed
---

# ADR 0038: a function named like an assertion that can't fail doesn't count

Status: accepted (Python).

## Context

The assertion-drop rule ([[0027-python-assertions]]) counts any call whose name starts with
`assert` (or is `fail`, `failIf*`, `failUnless*`), so library checks like
`np.testing.assert_allclose` and `self.assertEqual` count without testguard reading the
library. That opens a cheap evasion: define `def assert_ok(x): pass`, swap `assert x == 5` for
`assert_ok(x == 5)`, and the count stays the same. Before this, it only warned, as a changed
check ([[0037-weakened-checks]]). The same goes for gutting an existing `assert_valid` helper
in a module the test imports.

## Decision

- A function testguard can read (in the test file, or a module it imports with
  `from x import name` and that testguard already follows) whose name looks like an assertion
  is **hollow** when its body provably checks nothing: no `raise`, no call except to
  assertions, and no assertion that can fail (`pass`, a docstring, `return x`, `assert True`).
  Any other call (`validate(x)`, `jsonschema.validate(...)`) may raise, so the function counts
  as real; swapping one in for an `assert` still warns as a changed check. A call to a hollow
  function, by its plain name or as `self.`/`cls.` for a method, doesn't count.
- A call inside the body to another hollow function doesn't make it real; this is worked out
  by starting with all of them hollow and taking out each one that checks something, until
  nothing changes (so `assert_a` calling `assert_b` calling `assert_a` stays hollow, with no
  endless loop).
- A def nested inside a function (a Flask route named `fail` inside a test) is left out, since
  its name doesn't reach the rest of the file.
- Names testguard can't see (`np.testing.assert_allclose`, `pd.testing.assert_frame_equal`)
  still count by name, as before.

## Why

- Nothing honest swaps a real check for a function that provably checks nothing, so blocking
  costs no false block: the Go, Python and held-out eval scores didn't move.
- An earlier idea, counting only assertion names testguard can see, would have stopped counting
  every library check and blocked honest moves to them. This leaves library names alone.
- In Rust, the names are a plain `HashSet<String>` built once per file version and kept on the
  walk's `Ctx`, the same shape as the imported skip names; methods are stored as `.name` so a
  method and a module function with one name stay apart without a second set or an enum.

## Consequences

- A helper that delegates to a checker without an assertion-like name
  (`def assert_valid(x): validate(x)`, common with jsonschema, pydantic and mocks) counts, so it
  costs no ping. The price: a no-op that makes any call (`def assert_ok(x): print(x)`) counts
  too, and only warns ([[blind-spots]]).
- A hollow `assert_*` def nested inside a test still counts ([[blind-spots]]). One reached
  through `import helpers; helpers.assert_ok(...)`, or inherited from another module, doesn't
  since [[0042-checks-in-helpers]].

## In an interview

The cheat keeps the shape of a check and removes its substance, so the fix reads the substance:
a function that claims to assert but can't fail is no assertion. It's a fixed-point over a
small set of names, deterministic, and scoped to code testguard already parses, so no library
has to be read.
