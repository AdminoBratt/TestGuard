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

- **The rule** ([[0044-checks-in-helpers]]): a test's checks include those of the functions it
  calls, followed by import and scope through the same file, imports, base classes and
  `conftest.py`. `python::module` reads one file, `Helpers` in `lib.rs` follows the calls.
- **Unchanged test files are found too**: `diff.rs` looks up the tests that name a helper that
  lost a check (`weaker_helpers`).
- **A no-op `assert_*` reached through `import helpers`** or inherited no longer counts, which
  closes half of an open row on [[blind-spots]].
- **Seven fixtures**, `python-helper-*`: gutted, gutted with a token assert added, call dropped,
  no-op through a module, guard dropped, honest moves, a library's `testing.py`; and a CLI test for unchanged test files.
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

**Is Pillow's new block a common shape?** Its `roundtrip` helper gave its checks back to the tests,
and one test no longer has a check that only ever ran for another mode. On the same release pairs
(347 finished this time), 732 tests blocked for lost assertions: none had both a weaker helper and
new checks of its own, and 54 (in 5 files) had only a weaker helper. So it stays a block.
Warning on every weaker helper would clear those 54 tests, but the two written cheats of this
kind would only warn too, and Admino asked to close that hole.

**On the parse cache.** After merging [[0041-read-each-python-module-once]] the findings on tests
were compared again, one release pair at a time: the same on 221 pairs, and 3 pairs couldn't be
compared because the old build ran out of time. The first try was wrong on tornado (its
`testing.py` was followed again, as a file unittest would find), so that has a fixture now.

| Seconds, best of 3 | main | This change |
| --- | --- | --- |
| click, whole release (41 files) | 0.74 | 1.07 |
| flask, whole release (8 files) | 0.39 | 0.48 |
| django, whole release (35 files) | 2.5 | 3.2 |
| sympy, whole release (537 files) | 14.4 | 21.0 |
| click, one test file edited | 0.24 | 0.34 |
| django, one test file edited | 0.44 | 0.50 |
| sympy, one test file edited | 0.48 | 0.54 |

Gutting Django's shared `check_html` helper (one file edited) now blocks 112 tests in files that
didn't change, in 0.8 s; main says nothing, in 0.13 s.

Raw rows and scripts: the project's data folder,
`testguard/mining/helper-checks-releases-2026-12-22/`.

**After the review of PR 103.** The reviewer's hand-made cases found one false block and two
silent cheats, all from helpers behind another module: a helper moved to a new module and passed
on by the old one blocked, gutting one behind such a module was missed, and so was deleting a
helper and putting a no-op in its place. All three are fixed, each with a fixture
(`python-helper-reexport-honest`, `python-helper-reexport-gutted`, `python-helper-replaced`) that
also runs through git with the tests unchanged. Findings on tests stayed the same on 229 release
pairs, so real releases don't show these shapes; hand-made cases do. Gutting Django's
`check_html` now blocks 145 tests instead of 112: the rest inherit it through another test file.
The search for callers was cubic (3,000 chained helpers took 26 s for the reviewer) and is now
about 1 s.

Following helpers across modules costs more time. Against main (before PRs 105 and 106), best of 3:
a one-file edit goes from 0.28 to 0.34 s (click), 0.43 to 0.52 s (sympy) and 0.38 to 0.57 s
(django); a whole release from 0.72 to 1.20 s (click), 0.41 to 0.54 s (flask), 2.4 to 3.2 s
(django) and 12.3 to 21.5 s (sympy). The table above is from before the review.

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
- Reading the helpers costs about 0.1 s on a one-file edit and up to 45% on a whole release.
  Reading a file's functions in its first parse would save some of it.
- Next on [[roadmap]]: items 1b, 2a, 2b and 4, all planned or waiting for a real case.

## Connections

- [[2026-12-22-mine-assert-helpers]]: the mining this is built on
- [[0044-checks-in-helpers]]: the decision
- [[blind-spots]]: what's still open
