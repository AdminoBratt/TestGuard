---
title: 2026-12-18 Python blind-spot sweep
type: log
tags: [note, agent-safety, testing]
date: 2026-12-18
created: 2026-12-18
updated: 2026-12-20
status: seed
---

# 2026-12-18 Python blind-spot sweep

## Goal

Admino's ask (2026-12-18): after the 48 honest Python commits, go through the Python rows of
[[blind-spots]] one at a time, as the Go sweep did ([[2026-12-17-blind-spot-sweep]]): fix
every blind spot that needs no trade-off, and look again at each trade-off for a clean fix. One
PR per row, each measured on the Python dataset ([[testguard-eval-set]]).

## What was done

- Custom pytest names (`python_files`, `python_functions`, `python_classes`): read from the
  base version of every pytest config above a changed Python file and added to the defaults
  ([[0029-python-test-names]]). Adding only ever adds tests, so no new false block. Python eval
  unchanged. Review nit, logged as a known false block: a `check_*` method in a
  `unittest.TestCase` class counts though unittest only runs `test*`.
- 2026-12-20: other runners and coverage. The task runners in `pyproject.toml` (`[tool.poe]`,
  `[tool.pdm.scripts]`, each hatch env's `scripts`), `[tool.coverage]`, setup.cfg's
  `[coverage:...]` sections and `.coveragerc` are protected ([[0026-python-protected-parts]]):
  lowering `fail_under` lets deleted tests pass coverage. Hatch env dependencies stay free.
  Honest edits there join the tox.ini known false block. Both eval scores unchanged.
- 2026-12-20: the PR 53 review found more runner settings that change what runs: `hatch.toml`
  (hatch's own file), a hatch env's `env-vars` (`PYTEST_ADDOPTS`), hatch-test's
  `extra-args`/`default-args`, and `[tool.taskipy]`, `[tool.rye.scripts]` and pixi tasks (also
  in `pixi.toml` and per feature). All are now compared the same way; dependencies stay free.
  Its review found settings moved between neighbouring tables (`[tool.pytest.ini_options]` to
  `[tool.tox.ini_options]`) compared equal, since the parts were joined without labels (on main
  since PR 42). Each part now carries its key path.

- 2026-12-20: pytest hooks outside the conftest. Every changed non-test Python module's
  `pytest_*` hooks are compared like a conftest's ([[0026-python-protected-parts]]), since any of
  them can be a plugin. Files without `pytest_` aren't parsed. Honest hook edits join a known
  false block row. Both eval scores unchanged.

- 2026-12-20: emptied parametrize (PR 55 review). `parametrize` with an empty literal list of
  values, as a mark or as `metafunc.parametrize` in `pytest_generate_tests`, counts as a skip
  ([[0028-python-skips]]). Cases cut any other way (a narrowed list, a computed empty list) are
  logged as a trade-off row. Both eval scores unchanged.

- 2026-12-20: narrowed parametrize warns. Per Admino's rule (known gaps are fixed now, not left
  for a later milestone), the narrowed literal list is no longer an M4 item: a surviving test
  with fewer literal `parametrize` cases gets a warning (`rules::fewer_cases`), skipped when the
  same change already blocks as a skip. Computed values stay a trade-off. Both eval scores
  unchanged.
  The PR 58 review noted stacked `parametrize` decorators multiply, so moving values between
  them could cut cases at the same sum; the count is now their product.

- 2026-12-20: skips from other modules ([[0031-python-imported-skips]]). A test that uses an
  imported name holding a skip (a helper calling `pytest.skip`, `@requires_cftime` defined as a
  tuple from `_importorskip`) counts it, reading the module in the same version as the test; a
  test file that only imports a changed skip-holding helper is checked too. Honest new
  skip-holding helpers block the tests that use them, logged as a known false block. The Python
  eval scores are unchanged: the xarray case folder holds only the test file, so its mark isn't
  there to follow.

- 2026-12-20: Django-style `tests.py`. A `test*.py` that pytest doesn't collect is now a test file
  that unittest discovers, with only `TestCase` methods counted ([[0025-python-test-identity]]),
  which removes the old trade-off (a `testing.py` helper with `test*` functions counted). Both eval
  scores unchanged.

- 2026-12-20: base test class from another file. `class Refunds(BaseTest)` with `BaseTest` imported
  from a module where it is a test class is now a test class ([[0031-python-imported-skips]]), so
  its deleted tests block; this removes the old trade-off (counting every class with `test*`
  methods). Both eval scores unchanged.

- 2026-12-20: assertion moved into a nested `def`. A nested `def` whose name is never used in the
  test body no longer counts its assertions ([[0027-python-assertions]]), so moving an assertion
  into a def nobody calls blocks as a dropped assertion; a helper def that is called (or passed
  on) still counts, so the old trade-off is gone. Python eval scores unchanged.

- 2026-12-20: a bare `check` alone on a line no longer counts as a use of a nested def, so naming
  the def after its assertions moved in no longer hides the drop. No new false block: a bare
  name statement does nothing in honest code. Python eval scores unchanged.
- Left: the `assert_ok` no-op row stays a trade-off. Not counting bare-name `assert*` calls whose
  def asserts nothing would also block an honest `def assert_valid(x): validate(x)` helper, which
  a test can't tell from a no-op, so it isn't tiny and adds a false block.

- 2026-12-20: `Test*` class with `__init__` or `__new__`. pytest never collects it, so its methods
  are no longer tests when the class is test-named only by pattern ([[0025-python-test-identity]]);
  a `TestCase` subclass still runs, so it counts. Adding a constructor to hide tests still blocks
  (the tests vanish from the after version), so no new blind spot; the old false block row is
  deleted. Fixtures `python-init-class-honest-delete`, `python-init-added-hides-tests`. Both eval
  scores unchanged.
- Kept: the `check_*` method in a `TestCase` class row stays a trade-off. A clean fix needs the
  class's whole base chain to be known as plain unittest, and a base from another module or a
  mixin would make an honest unknown-base class miss deleted tests (a new blind spot).
- 2026-12-20: `parametrize("x", CASES)` with `CASES = [...]` assigned at module level in the same
  file now counts its literal list, so narrowing it warns like an inline list. No new false block
  (a warning only; a literal turned computed warns too). Imported or computed values stay the
  trade-off. Fixture `python-cases-name-narrowed`. Both eval scores unchanged.
- Looked at, no clean fix: the `if`/`try` module-level move (an import guard can't be told from
  `if numpy is None:`, as the `python-test-under-if` fixture shows), `pytest.xfail` inside `raises`
  (leaving it out hides `with pytest.raises(Exception): pytest.skip()`), `src/_pytest` protection
  (needs the import path).

## Decisions and why

- All configs on the path count, not only the one pytest would pick, because the folder pytest
  starts from is unknown.

## Next steps

- The trade-off rows are all re-checked: fixed the same-file name for computed parametrize; the rest have no clean fix (`assert_ok`, `check_*` in TestCase, `if`/`try` move, `xfail` in `raises`, `src/_pytest`, imported parametrize values, helper assertions `check_refund` still to re-look only if a case shows it). The sweep is done unless the dataset shows a new row.
