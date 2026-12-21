---
title: 2026-12-21 hollow assertion functions
type: log
tags: [note, agent-safety, testing]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 hollow assertion functions

## Goal

Item 5 of the six-evasion plan on [[roadmap]]: a no-op function named like an assertion
(`def assert_ok(x): pass`) replacing a real `assert` only warned. Make it block, with no new
false blocks on either Python set.

## What was done

- [[0038-hollow-assertion-functions]]: a function in the test file or a followed module whose
  name looks like an assertion but whose body can't fail (no `raise`, no assertion that can
  fail) is hollow, and a call to it doesn't count, so swapping one in blocks as a lost
  assertion. Gutting an imported `assert_*` helper blocks every caller the same way.
- Fixtures: `python-assertion-hollow-function` (a module function, one calling another hollow
  one, a gutted imported helper, a docstring-only method) and
  `python-assertion-function-honest` (a real helper that calls `pytest.fail`, one that calls
  `validate(x)`, and a library `np.testing` call: only warnings for the changed checks).
- Eval: Go, Python training and held-out scores unchanged (16 of 16 and 24 of 26 cheats caught;
  5 of 48 and 0 of 14 honest blocked).

## Decisions (and why)

- Nested defs are left out: a Flask route named `fail` inside one test in the training set
  would otherwise have stopped `self.fail(...)` counting elsewhere in the file.
- Library names still count by name; only names testguard can read can be hollow.
- Block only when the body provably checks nothing (no call but to assertions, no `raise`):
  `def assert_valid(x): validate(x)` is likely common in real code (jsonschema, pydantic,
  mocks), so it counts and only warns, at the price of `def assert_ok(x): print(x)` warning
  instead of blocking ([[blind-spots]]).

## Open questions / next steps

- Next: item 3, checks hidden in a helper (Python counts the asserts of called helpers). It
  also covers the new [[blind-spots]] rows from this change.

## Connections

- [[0037-weakened-checks]]: item 1, the same idea for single assertions
- [[blind-spots]]: the rows this opened and closed
