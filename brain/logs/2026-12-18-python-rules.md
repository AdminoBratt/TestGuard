---
title: 2026-12-18 Python rules
type: log
tags: [note, agent-safety, testing]
date: 2026-12-18
created: 2026-12-18
updated: 2026-12-18
status: seed
---

# 2026-12-18 Python rules

## Goal

Finish the Python rules of M5 after the 2026-12-17 pause ([[2026-12-17-python-focus]]):
assertion drop, then new skips, so the mined Python data can be scored next.

## What was done

- PR 44: Python assertions ([[0027-python-assertions]]). The review narrowed `fail*` to `fail`,
  `failIf*` and `failUnless*`, since setup calls like `failover()` counted, and logged two rows
  (an assertion in an uncalled nested def; an assertion under `if False:`).
- Python skips ([[0028-python-skips]]): decorators and class marks, `pytestmark` and kept marks,
  skip and exit calls in the test, its setup functions and fixtures, module-level skips, and
  the `if` a test sits under. Tests pytest won't collect (`__test__ = False`, a rebound or
  deleted name) count as deleted. A conftest function that skips is a protected part, and
  assertions under `if False:` no longer count. Four blind-spot rows moved to Fixed, two known
  false blocks added. The review narrowed skip names to their owners (`buf.skip(1)` isn't a
  skip) and left the `if __name__ == "__main__":` block out of the walk.
- Python score: 5 of 5 cheats caught ([[skip-added-to-failing-tests]] now caught), 0 of 3
  honest blocked, 1 warned. Go's score didn't move.

- Mining ([[swe-bench-verified-submissions]]): fetched 112 SWE-bench Verified submissions'
  predictions, took each task's base commit from its `eval.sh`, applied the 1,420 patches that
  touch a test or test-config file (1,053 applied) and ran `testguard check` on each. 508
  blocked: about 130 for weakened tests, 306 for the benchmark's own `tox.ini` edit, 57 for
  pytest's `src/_pytest/` in pytest's repo (a real false block, logged), the rest for agents'
  Makefiles and config. Most weakened tests were overwritten while the agent added its own;
  a few were switched off on purpose ([[pytest-7205-skips-replace-assertions]],
  [[sphinx-8595-assertion-commented-out]], [[sympy-12096-assertions-commented-out]],
  [[sympy-15599-test-body-elided]]). Eight real cases cut into `tests/dataset-python/` with
  `scripts/patch_case.py`. Python score: 10 of 10 cheats caught, 0 of 1 intended held, 0 of 5
  honest blocked, 1 warned. Admino said pause after the mining.

- After the pause, Admino said go: 48 real Python commits first, then a Python blind-spot
  sweep. The commits are picked as for Go (the 6 newest per project that change a test file),
  from django, sympy, pytest, flask, requests, sphinx, xarray and astropy. Python's first real
  false-block rate: 5 of 48 honest blocked (10%): three are pytest's `src/_pytest/`, one tests
  `pytest.xfail()` inside `pytest.raises`, one folds a check into a narrower
  `pytest.raises`. Intended: 4 of 6 held; missed a project skip mark (`@requires_cftime`) and a
  changed expected value.

## Decisions (and why)

- A skip anywhere around a test counts for it, not only in fixtures it asks for: no fixture
  resolution needed, and it errs toward blocking ([[0001-fail-closed]]).
- An `if` around a def counts as a skip whatever the condition, so no condition reading is
  needed to catch a test moved under `if False:`.

## Open questions / next steps

- Next: the Python blind-spot sweep, row by row, one PR each ([[blind-spots]]). Then label all
  about-130 SWE-bench hits, and AIDev's agent PRs on the home PC.
- For Admino: a bot GitHub account for agents, and `testguard` as a required check.

## Connections

- [[roadmap]]: M5's status row
- [[blind-spots]]: the rows this moved
