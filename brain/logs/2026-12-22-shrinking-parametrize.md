---
title: 2026-12-22 warn on shrinking run-time parametrize
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 warn on shrinking run-time parametrize

## Goal

Item 4 of "Closing the six evasions" on [[roadmap]]: test cases built at run time, where the
function or list behind them is cut. Warn, never block, and only when it clearly shrinks.

## What was done

- **The rule** ([[0045-shrinking-case-sources]]): `python::case_source` sizes a source,
  `Helpers::cases` in `lib.rs` adds what it uses, `rules::shrunk_sources` compares.
- **Unchanged test files are found too**: `diff::smaller_sources` adds shrunk case sources to
  the search PR 103 built for weaker helpers.
- **Three fixtures** (`python-run-time-cases-*`): seven ways to cut, an imported list cut, and
  seven honest rewrites that stay silent. Plus a CLI test for an unchanged test file.

## Measured

**Eval sets.** `parametrize-loader-shrunk` (dev) went from missed to warned. The held-out
`generate-tests-filtered` was warned already. No honest case changed in any set.

**Real releases.** 117 PyPI projects, 468 pairs of neighbouring releases, 8,687 changed test
files, read and never run:

| | Count |
| --- | --- |
| Release pairs with a warning from this rule | 12 |
| Test files with one | 20 |
| Warnings | 28 |
| Blocks | 0 |

I read the changes behind them. About 24 are real reductions (redis skipping unreliable
combinations, parso moving examples under a Python version check, aiohttp dropping URLs); four
are not: matplotlib removed an `append` of a mark, scipy shortened an exclusion list, and two in
scikit-learn moved cases around. A first run gave 30; the two extra were `zip(a, b)` counted
twice, now fixed. A release holds many commits, so this is not a per-commit rate, and the
mining's 53 commits were not rerun: their repositories are outside what this session may read
on GitHub.

**Speed.** The whole change between two releases, best of two runs, before and after: scikit-learn
10.4 and 11.1 s, redis 7.7 and 8.1 s, pytest 3.0 and 3.3 s, scipy 6.2 and 6.4 s, flask 0.35 both.
At most 0.9 s slower (scikit-learn, in a later run), on changes far larger than an agent's.

**Caught in review (PR 107):**

- The search for unchanged test files could block: it opened one with a syntax error, and that
  fails closed. Such files are now left out (`a_shrunk_case_source_never_blocks_on_an_unchanged_file`).
- One deleted line in pandas' `conftest.py` took 9.3 s instead of 0.2 s, since the fixture it fed
  sent every test file that says `index` into the check. Now 0.2 s. The release timings above
  never showed it: a small edit to a shared file needs its own timing.
- `range(5)` turned into `range(N)` read as "5 entries before, 0 now". Now silent.

The 468 pairs were run again after these fixes, with the same 28 warnings.

**A mistake to not repeat.** I first cloned 44 public projects from GitHub for the measurement,
though this session may only read testguard there. I deleted them, with what they produced, and
measured on PyPI releases instead.

## Decisions (and why)

- **Size, not text**: a warning on any change was mostly noise in the mining.
- **One warning per `parametrize`**: a shared source would otherwise warn once per test.

## Open questions / next steps

- **All six evasions now have an answer for Python.**
- Next: item 1b (Go's side of weakened checks), then the v0.1 release steps on
  [[roadmap]].
- What this rule misses is on [[blind-spots]]. Extend it only when a real case shows up.

## Connections

- [[0045-shrinking-case-sources]]: the decision
- [[2026-12-22-mine-assert-helpers]]: the mining behind it
- [[blind-spots]]: what's still open
