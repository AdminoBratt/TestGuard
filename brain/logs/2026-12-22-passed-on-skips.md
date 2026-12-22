---
title: 2026-12-22 passed-on skips
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 passed-on skips

## Goal

Close the hole [[2026-12-22-speed-round-2]] found: `app/a.py`'s helper `need` starts to skip,
`app/u.py` only passes it on (`from app.a import need`), the test imports it from `app.u`, and
the skip goes unnoticed. Without undoing that round's speed, and without new honest blocks.

## What was done

- A skip is followed by name through any number of modules, renames, `import *` and a package's
  `__init__.py` ([[0031-python-imported-skips]], extended; it needed no new ADR). Three ways in
  are covered: the helper starts to skip, a module in between starts to take the name from one that
  already skipped, and a changed test starts to use an untouched chain.
- It also closes two neighbours: a skip helper that lives in another *test* file now reaches
  the unchanged tests that import it, and a skip helper honestly moved into another module that
  passes it back no longer blocks (it looked like a new skip).
- Two fixtures (`python-passed-on-skip-helper`, `python-passed-on-skip-helper-moved`), a CLI test, and
  22 hand-made cases outside the repo: all right. The branch of the speed round missed 17 of them.

**Findings and speed**, against the speed round's branch, on edits cut from releases of 26 PyPI projects:

| Seconds per check | Speed round's branch | This |
| --- | --- | --- |
| 272 small edits, median | 0.14 | 0.14 |
| 272 small edits, 90th percentile | 0.31 | 0.30 |
| 272 small edits, slowest | 0.8 | 1.0 |
| 52 whole releases, median | 1.4 | 1.4 |
| 52 whole releases, 90th percentile | 9.3 | 8.9 |
| 52 whole releases, slowest | 13.8 | 14.5 |

Exit code and output are the same on all 324, so no new honest blocks there, and the three eval
scores didn't move. Two projects ran at once, so compare the columns, not with other logs. In
total the small edits cost about 5% more and the whole releases about 3%.

The first version was about 20% slower in total, up to twice as slow on some edits, because it
parsed every module a test's imports lead through. Now the import lines are read off the text, and
nothing is parsed unless a module on the way does hold a skip under that name.

## Decisions (and why)

- **A module on the way never blocks.** If it is in an odd encoding it is read anyway, and a
  broken test file that only stands on the way is left out. Neither changed, so neither can be the
  cheat, and before this they were not read at all.
- **The search looks only for names with more skips than before.** Most edits have none, so most
  checks never search.

## Open questions / next steps

- **New blind spot, in `main` too:** an `assert*` function emptied outside test code isn't noticed by
  unchanged tests, even when they import it directly ([[blind-spots]]). Count the honest blocks
  before building it.
- This stands on the speed round's PR (113), which has to merge first.
- Windows was not timed.
- The hand-made cases and timing rows are in the project's data folder
  (`testguard/mining/passed-on-skips-2026-12-22/`).

## Connections

- [[0031-python-imported-skips]]: the rule
- [[0041-read-each-python-module-once]]: why the speed matters
- [[2026-12-22-speed-round-2]]: found the hole
