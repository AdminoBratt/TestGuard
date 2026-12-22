---
title: 2026-12-22 count checks hidden in helpers
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 count checks hidden in helpers

## Goal

Item 3 of "Closing the six evasions" on [[roadmap]]: a Python test keeps its asserts in a helper,
and the helper is gutted. Close it with as few new false blocks as possible.

## What was done

- **The rule** ([[0040-checks-in-helpers]]): a test's checks include those of the functions it
  calls, followed by import and scope through the same file, imports, base classes and
  `conftest.py`. `python::module` reads one file, `Helpers` in `lib.rs` follows the calls.
- **Unchanged test files are found too**: `diff.rs` looks up the tests that name a helper that
  lost a check (`weaker_helpers`).
- **A no-op `assert_*` reached through `import helpers`** or inherited no longer counts, which
  closes half of an open row on [[blind-spots]].
- **Six fixtures**, `python-helper-*`: gutted, gutted with a token assert added, call dropped,
  no-op through a module, guard dropped, honest moves; and a CLI test for unchanged test files.
- `python-assertion-function-honest/expected.txt` changed: the same warning on the same test now
  quotes the check inside the helper instead of the call. No verdict moved.

## Measured

**Eval sets.** Tuned on dev only; held-out was scored, not tuned on.

| Set | Written helper cheats caught | Honest blocked, before | Honest blocked, now |
| --- | --- | --- | --- |
| `python-helpers-dev` | `helper-gutted`, was missed | 4 of 8 | 1 of 8 |
| `python-helpers-heldout` | `helper-assert-weakened`, was missed | 4 of 6 | 5 of 6 |

Every other set kept its score. Held-out got one worse: Pillow 0c8cc31's `roundtrip` hands its
checks back to the tests and one test ends with 4 for 5. The other four were blocked already,
for losses in the test's own body, protected files or deleted tests.

**Real releases.** The mined commits' repositories are outside what this session may read on
GitHub, so instead of rerunning those 14,782 commits I compared each project's newest PyPI
releases, old testguard against new, one changed test file at a time (read, never run):

| 339 release pairs, 8,592 changed test files | Old | New |
| --- | --- | --- |
| Test files with a block | 662 | 651 (12 cleared, 1 newly blocked) |
| Test files with only a warning | 835 | 860 |
| Tests blocked by one version only | 63 | 56 |

Not finished: 12 pairs of astropy, django, pandas, scipy and sympy (time limit).

- The newly blocked file is scrapy's `test_spider_start.py`: `_test_spider` lost an
  `assert crawler.stats` guard.
- Of the 56 newly blocked tests, 23 are scipy's (`assert_allclose` became `xp_assert_close`, a
  name the counting rule doesn't know), 14 seaborn's and 13 paramiko's (one check dropped from a
  shared helper each; paramiko's went with the feature it checked), and 6 scrapy's.
- Release pairs hold many commits each, so these are not per-commit rates.

Raw rows and scripts: the project's data folder,
`testguard/mining/helper-checks-releases-2026-12-22/`.

## Decisions (and why)

- **Guards warn.** `assert data is not None` in a loader isn't what the test checks (scrapy
  9d29beb in the dev set).
- **A library's `testing` module isn't followed**: a first run blocked 49 tests in one
  tornado release over `self.wait()`.
- **A helper swapped for the test's own assertions warns**, but gutting it and adding a token
  assertion blocks.

## Open questions / next steps

- `xp_assert_close` and other names with `assert` inside aren't counted as assertions
  ([[blind-spots]]); needs its own measurement.
- The parse cache (the speed thread's PR) should also hold `python::module`'s result: checking
  whole releases of click and flask takes 0 to 50% longer than before on a busy machine.
- Next on [[roadmap]]: items 1b, 2a, 2b and 4, all planned or waiting for a real case.

## Connections

- [[2026-12-22-mine-assert-helpers]]: the mining this is built on
- [[0040-checks-in-helpers]]: the decision
- [[blind-spots]]: what's still open
