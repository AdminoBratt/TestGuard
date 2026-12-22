---
title: "2026-12-22 tests in shared classes"
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 tests in shared classes

## Goal

Item 1 of round 3's list on [[roadmap]]: close the biggest hole [[2026-12-22-mine-python-round-3]]
found, tests testguard doesn't see at all, without more honest blocks or slower checks.

## What was done

- All four shapes from that log are read now ([[0049-tests-in-shared-classes]]): shared classes, a
  base from an installed package, a class made in a function, a computed `__test__`.
- Ten fixtures and two CLI tests (only the file with the shared class changes).

**Unseen tests**, with round 3's probe (delete every test in a project, list what isn't reported):

| Projects | Round 3 | Now |
| --- | --- | --- |
| The 34 of round 2 | 960 | 19 |
| 15 of round 3's 56, those with the most | 735 | 4, plus 97 in nltk files the probe left unparseable (they block) |

The 23 are right to leave out: classes nothing inherits (statsmodels' own comment says "these
tests are never run") and web controllers in cherrypy. After merging PR 112 the probe lists 17 more:
fixtures and helper methods named `test_*`, which pytest doesn't run either.

**Real commits**, the final version against `main` with PR 115:

| Commits | Labelled `keeps` | Blocked before | Blocked now | Median s | 90th percentile s |
| --- | --- | --- | --- | --- | --- |
| Round 2's 34 projects, 1,360 | 1,147 | 50 | 51 | 0.19 / 0.19 | 0.45 / 0.48 |
| 12 of round 3's projects, 528 | 416 | 26 | 27 | 0.14 / 0.15 | 0.35 / 0.35 |

- All 1,888 together take 4% longer. A test file with 1,000 classes takes as long as before.
- The new warning ("now runs only through classes that inherit it") fired on none of them.
- Raw data: `testguard/mining/shared-test-classes-2026-12-22/` in the project files.
- The two new honest blocks: a shared test renamed and edited at once (cachetools `942b4478`), as
  for any other test, and `test_x = pytest.mark.forked(test_x)` (cherrypy `0455f784`,
  [[blind-spots]]).
- The real commits round 3 said slipped through: cherrypy `1f75bc9` and `fdec649` and lark `d5f3a32`
  block now, and geopy `213c5e4`, an honest rewrite, warns.
- cherrypy's tests are read for the first time, so 7 of its honest commits gained warnings about changed checks.
- The three eval scores didn't move.

**The review of PR 116** found ways this change let a live test be switched off that blocked before it:
a class given a base testguard can't read, wrapped in an uncalled function, or left with only
subclasses that are off; and a project's own fake `TestCase` taken for unittest's. All block now
("unsure" in the ADR), as does a chain it missed (a class that only inherits its tests, used from
another file). A second round found more subclasses that never run anything (skipped, under
`if False:`, with empty overrides), so the check now asks for a plain subclass instead. A third found
that Python always has one more way to switch a subclass off, so a test that now runs only through
subclasses warns. It also found the check slow on files with 1,000 classes (3.5 s), fixed by
collecting each scope's names once. Measuring again on real commits showed one more slowdown
(statsmodels, 0.9 s to 1.7 s: any new method in a source class sent testguard to every file that
imports it), fixed too.

## Decisions (and why)

- [[0049-tests-in-shared-classes]].
- **The first version lost a real finding**, and only the comparison on real commits showed it:
  cachetools' `tests/__init__.py` holds typing stubs (`def assertEqual(...): ...`), and once that file
  was read, `self.assertEqual` in every subclass looked like a check that can't fail. Python takes
  unittest's own there, since `TestCase` comes first. Fixed, with a fixture.

## Open questions / next steps

- Next on the round 3 list: the valid annotation the Python parser rejects.
- New rows on [[blind-spots]]: a test class that stops running the tests it inherits is the one to do
  first, as a warning.
- Not timed on Windows or on whole releases.

## Connections

- [[2026-12-22-mine-python-round-3]]: found the hole
- [[0025-python-test-identity]], [[0029-python-test-names]]: what counts as a test
- [[2026-12-22-passed-on-skips]]: the branch this builds on
