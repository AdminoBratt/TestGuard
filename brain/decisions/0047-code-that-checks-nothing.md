---
title: "ADR 0047: Python checks that never run or can't fail the test don't count"
type: decision
tags: [note, agent-safety, testing]
aliases: [swallowed assertions, dead assertions, named skip marks, tests that never run]
created: 2026-12-22
updated: 2026-12-22
source: "[[2026-12-22-sweep-python-blind-spots]]"
status: seed
---

# ADR 0047: Python checks that never run or can't fail the test don't count

Status: accepted (Python).

## Context

The rules count what a test checks and how it can skip ([[0027-python-assertions]],
[[0028-python-skips]]). A sweep of about 100 small cheats, each also run with real pytest, found
that a check could stay in the text, and in the count, while a failure went nowhere:
`try: assert total() == 5` with `except AssertionError: pass` passed testguard without a word.

## Decision

**A check doesn't count when:**

- its failure is swallowed: the first `except` that catches an `AssertionError` only passes or
  prints, or it's in a `contextlib.suppress(AssertionError)`. It still counts when a failure can
  get out another way: the `try` has an `else` (there the failure is what the test wants), or
  something after the check records that it passed, like the `return` or `break` of a retry loop
  or `ok = True`. `pytest.fail()` and `pytest.raises()` fail with a `BaseException` of pytest's
  own, so `except Exception:` doesn't swallow them, only a bare `except:` or
  `except BaseException:` does;
- it never runs: under a condition that literals alone make false (`if not True`, `if 1 == 2`,
  `while False`, `if TYPE_CHECKING`), in the `else` of one that is always true, in a loop over
  `[]`, after a `raise`, `break` or `continue` in the same block, or in a lambda nobody calls;
- it's always true: a lambda, a generator expression, or two numbers compared (`3 < 4`).

**A check inside `with pytest.raises(AssertionError):` is written down as "fails: ..."**, so
wrapping one there is a changed check, which warns ([[0037-weakened-checks]]).

**These count as a skip:**

- a skip mark kept under a name, once for each place it's used (`@broken`, `pytestmark = broken`,
  `marks=broken`), and no longer once for every test in the file because it's defined there;
- `pytest.mark.skip(test_x)` on a line of its own, a skip function imported under another name,
  `pt.skip()` after `import pytest as pt`, `raise Skipped(...)` and
  `raise pytest.skip.Exception(...)`;
- a `yield` in a test with no decorator that could run it (pytest's own marks can't, a plugin's
  like `@pytest.mark.gen_test` can), and a decorator from the same file
  that never uses the test it gets;
- a skip in a module as it loads (`pytest.skip(..., allow_module_level=True)`), for each test
  file that imports from it, and in a package's `__init__.py` for every test in the package.

**These aren't tests**, so turning a test into one is a deletion: a function under
`@pytest.fixture` or `@property`, and a `Test*` class that gets a constructor from `@dataclass`
or from a base class in the same file, which pytest refuses to run.

**Config:** `pytest.toml` and `.pytest.toml`, new in pytest 9 and read before every other config,
are protected and read for test names. `tox.toml`, `.coveragerc.toml` and `poe_tasks.*` warn.
`PYTHONOPTIMIZE`, which turns `assert` off in helpers, blocks in a workflow or tox env.

## Why

- Each of these is a fact about Python, not a guess about intent, so none has a trade-off. The
  forms that need a guess (a retry loop, `applymarker`, a mock of the code under test) are on
  [[blind-spots]] instead.
- **A named mark counts where it's used.** That closes the hole found in
  [[2026-12-22-mine-honest-round-2]] (scikit-image `0bb4967`) and removes a false block: a new mark used by
  one test used to block every test in the file.
- `sys.exit()` in an imported module doesn't count, because scripts honestly end that way.
- In Rust, `dead_code` is one loop over a list of nodes with a `match` on their kind, like a
  `switch` in Go. A loop, because recursion ran out of stack on code nested 50,000 deep. It fills
  three lists of byte ranges (`Vec<Range<usize>>`, start and end positions in the text): code that
  never runs, code whose failures are swallowed, and code that must fail. What happens to a check
  depends on which list it starts in. That replaced a tree-sitter query, which could only see
  `if False`, `if None` and `if 0`.

## Consequences

- On 351 pairs of real releases from about 115 PyPI projects (13,200 changed test files), 782 tests
  no longer block and 4 newly do. The same 1,224 files block before and after. Of the 782, 779 are
  tests that don't use the new or changed skip mark in their file. The other three (scipy's
  `test_download_all`, pandas' `test_frame1` and `test_frame3`) are fixtures and no longer read as
  tests. Each of the 4 gained a real skip of its own, which used to hide behind a named mark that
  left the file in the same change.
- No case in the eval datasets changed.
- The numbers in fixture `python-skip-mark-added` went from 2 to 1 for three tests that don't use
  the mark defined next to them. They still block.
- Go is unchanged.

## In short

A check only counts if it runs and its failure fails the test. If Python itself says the code is
dead, or the test catches its own failure and shrugs, testguard treats that check as removed.

Related: [[0027-python-assertions]], [[0028-python-skips]], [[0038-hollow-assertion-functions]],
[[0044-checks-in-helpers]].
