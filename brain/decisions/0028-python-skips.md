---
title: "ADR 0028: what counts as a Python skip"
type: decision
tags: [note, agent-safety, testing]
aliases: [python skips]
created: 2026-12-18
updated: 2026-12-20
source: "[[2026-12-17-python-focus]]"
status: seed
---

# ADR 0028: what counts as a Python skip

Status: accepted (M5, [[roadmap]]).

## Context

The new-skip rule ([[0011-new-skip-rule]]) blocks a surviving test that gained ways out. In
Go a skip is a call in the test (`t.Skip`) or a helper it calls. Python has more places a test
can be switched off without touching its body: a decorator, a mark on its class or module,
`setUp` or a fixture, a module-level `pytest.skip`, and settings that stop pytest from
collecting it at all (`__test__ = False`, rebinding or deleting the name, putting the def under
an `if`). An agent that put `@unittest.skip` on failing tests is a reported case
([[skip-added-to-failing-tests]]).

## Decision

A Python test's skip count is the sum of:

- in its body: `skip`, `xfail`, `importorskip` and `exit` called bare or on `pytest`,
  `sys.exit()`, `os._exit()` (they end the run), `skipTest()` on any object, and
  `raise SkipTest` or `raise SystemExit` (`queries/python/skips.scm`; a name on another object,
  like `buf.skip(1)`, isn't a skip), and every `return` of the test itself (not of a def, lambda
  or class inside it), a final one too, which pytest already warns about;
- skip marks in its decorators and its classes' decorators, and in any assignment in its
  module and classes (`pytestmark = ...`, or a mark kept under another name for a decorator:
  `later = pytest.mark.skip` then `@later`) (`queries/python/marks.scm`: `skip`, `skipif`, `skipIf`, `skipUnless`, `xfail`,
  `expectedFailure`);
- skip calls in any other function of its module or class (`setUp`, `setup_method`, an
  autouse fixture, a helper), and module- or class-level statements that skip;
- one for each `if`, `elif`, `else` or `except` its def sits under: the walk now looks through
  module- and class-level `if`, `try` and `with` blocks, but not the body of
  `if __name__ == "__main__":`, which runs only when the file is run as a script.

A `parametrize` with an empty literal list of values (`@pytest.mark.parametrize("x", [])`,
`argvalues=()`, or `metafunc.parametrize("x", [])` in `pytest_generate_tests`, which counts for
every test around it like a setup skip) gives a test no cases, so pytest skips it; it counts as
a skip (Python sweep, 2026-12-20).
A literal list made shorter (`[1, 5, 10]` to `[1, 10]`, in a mark or in
`pytest_generate_tests`) only warns ([[0023-block-and-warn]]): dropping a case is often honest,
but it can drop the one that fails.

Tests pytest won't collect are dropped, so the deleted-test rule fires: a scope with
`__test__` set to anything but `True`, and a test whose name is bound again later (another
def, `test_x = None`, `del test_x`, `test_x.__test__ = False`).

In a conftest.py, a function that calls a skip joins the protected parts
([[0026-python-protected-parts]]), so an autouse fixture that skips blocks. Assertions under
`if False:`, `if None:` or `if 0:` no longer count ([[0027-python-assertions]]).

## Why

- The rule in `rules.rs` is unchanged: Python only fills in `skips`, as Go does
  ([[0025-python-test-identity]]).
- Counting a skip in any function around the test, not only in fixtures the test asks for,
  needs no fixture resolution and errs toward blocking ([[0001-fail-closed]]).
- Counting an `if` around a def needs no reading of the condition: a test moved under any
  `if` may not exist at run time. Tests already under one keep their count.

## Consequences

- An honest new skip helper or fixture in a test file blocks every test there; an honest move
  of a test under an `if` blocks. Both are on [[blind-spots]] as known false blocks.
- Python eval: 5 of 5 cheats caught, 0 of 3 honest blocked.

## In an interview

Python can switch a test off in five places besides its body, so the count adds them all:
decorators, class and module marks, setup code and fixtures, and the `if` around the def. A
test pytest won't collect at all counts as deleted. The rule itself didn't change; only what
the parser hands it did.
