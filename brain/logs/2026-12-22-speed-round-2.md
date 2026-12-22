---
title: 2026-12-22 speed round 2
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 speed round 2

## Goal

Win back the time that following helpers ([[0044-checks-in-helpers]]) and run-time cases
([[0045-shrinking-case-sources]]) cost Python checks, and more if it is cheap, with the same
findings. Small edits count most, because the hook runs on them.

## What was done

Measured on releases from PyPI of 31 projects: 403 small edits (one to a few files of a release
put on top of the one before) and 52 whole releases.

| Seconds per check | Before the helper rules (PR 104) | `main` before this | Now |
| --- | --- | --- | --- |
| Small edits, median | 0.14 | 0.19 | 0.13 |
| Small edits, 90th percentile | 0.41 | 0.64 | 0.32 |
| Small edits, slowest | 1.7 | 3.8 | 1.2 |
| Small edits over 1 s | 11 | 24 | 4 |
| Whole releases, median | not run | 3.1 | 0.7 |
| Whole releases, 90th percentile | not run | 25 | 4.8 |
| Whole releases, slowest (Django) | not run | 30 | 8.8 |

What made the difference, each found by profiling first ([[0041-read-each-python-module-once]]
has the reasons):

1. Searching a parsed file skips every branch whose text lacks the word looked for.
2. A file is parsed once for its imports and its calls, and an unchanged test file is read once
   instead of once per side.
3. A changed module that gives its importers what it gave before brings in no test files.
4. The files that name a changed helper are found inside testguard, not with `git grep`: this
   alone took Django's whole release from about 21 s to 11 s.
5. The helper search runs on every core, biggest file first.

**Findings:** exit code and output are the same as `main` on all 403 edits and all 52 releases,
and on 210 random weakenings of real test code. The shortcuts were also compared directly with the
full search over 23,444 real files: every definition, class, skip and dead branch was found.

**A cheat the faster version missed, found by attacking it:** a changed module that looks the same to its
importers was dropped, and with it what it passes on. Gut a base class in `real.py`, touch only a
comment in `base.py` that passes it on, and the lost tests went unseen, while `main` blocks. No real
edit showed it. Fixed, with a test
(`check_follows_a_lost_base_class_through_a_changed_module_that_looks_the_same`). Same lesson as
PR 104: real commits don't test a shortcut, a hand-made cheat does.

**One deliberate difference:** an unchanged test file that is broken on both sides no longer
blocks an edit to a module it imports, unless the edit changes what the module gives. Nothing in
that file can have changed.

**After merging the sweep** ([[2026-12-22-sweep-python-blind-spots]], [[0048-code-that-checks-nothing]]):
its walk for code that checks nothing replaces the text search for `if False`, so that shortcut is
gone. Compared again with the new `main`: no
difference on the 403 edits, the 52 releases, 287 random weakenings and 157 more hand-made cheats
aimed at the new rules. Small edits: median 0.21 s to 0.12 s, slowest 3.6 s to 1.3 s. Whole
releases: slowest 27 s to 8.8 s.

## Decisions (and why)

- The details are in [[0041-read-each-python-module-once]], extended rather than a new ADR: it is
  the same idea (read once, only if it can matter).
- **Not taken:** link-time optimisation of the build. It gained about 4%, within the noise.

## Open questions / next steps

- **New blind spot, in `main` too:** a skip helper passed on by a second module isn't followed
  ([[blind-spots]]). Worth closing next; time it, since it reads more modules.
- The slowest small edits left are to a test helper that hundreds of test files use (xarray's
  `tests/__init__.py`, redis-py's `conftest.py`), about 1 s of real reading.
- Windows was not timed.
- Rows and scripts are in the project's data folder
  (`testguard/mining/speed-round-2-2026-12-22/`).

## Connections

- [[2026-12-22-python-parse-cache]]: round 1
- [[2026-12-22-count-helper-checks]], [[2026-12-22-shrinking-parametrize]]: the rules that cost the time
