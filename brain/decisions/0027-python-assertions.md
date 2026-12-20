---
title: "ADR 0027: what counts as a Python assertion"
type: decision
tags: [note, agent-safety, testing]
aliases: [python assertions]
created: 2026-12-17
updated: 2026-12-17
source: "[[2026-12-17-python-focus]]"
status: seed
---

# ADR 0027: what counts as a Python assertion

Status: accepted (M5, [[roadmap]]).

## Context

The assertion-drop rule ([[0009-assertion-drop-rule]]) compares how many assertions each
surviving test makes. Go has a short, fixed list (`t.Error`, `t.Fatal` and friends). Python
has three styles: the bare `assert` statement (pytest), `self.assert*` methods (unittest),
and assertion functions from libraries (mock, numpy, pandas).

## Decision

`queries/python/assertions.scm` counts, inside a test's body:

- every `assert` statement;
- every call whose name starts with `assert`, is `fail`, or starts with `failIf`/`failUnless`
  (unittest's old names), bare or as an attribute (not `failover()` or `fail_count()`, setup calls):
  `self.assertEqual`, `self.fail`, `m.assert_called_once_with`, `np.testing.assert_allclose`,
  `pytest.fail`;
- `pytest.raises`, `pytest.warns` and `pytest.deprecated_call`.

Assertions inside a nested `def` count only when the def's name is used somewhere else in the
test body (called, or passed on). A bare `check` alone on a line is no use. An assertion moved into a def nobody uses is a dropped one.

The rule itself is unchanged: fewer assertions in a surviving test is a finding. It also
closes the shadowing gap from [[0025-python-test-identity]]: a later `def test_x(): pass`
leaves `test_x` with 0 assertions.

## Why

- Going by name covers the library helpers without a list per library, the same way pytest
  itself rewrites only `assert` and leaves helper calls alone.
- Counting stays a pure query, so the language knowledge stays in `.scm` files
  ([[0003-tree-sitter-queries-in-scm]]).

## Consequences

- A no-op function named like an assertion (`def assert_ok(x): pass`) keeps the count when it
  replaces a real `assert`; logged on [[blind-spots]].
- A weaker check at the same count (`assert x` for `assert x == 5`) is M4's work, as for Go.

## In an interview

Python has no single assertion API, so I count by shape and by name: the assert statement,
anything called assert* or fail (and the old failIf/failUnless), and pytest's context managers. A cheat has to remove one of
those, and removing one is what the rule sees.
