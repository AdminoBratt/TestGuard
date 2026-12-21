---
title: 2026-12-21 Django base classes
type: log
tags: [note, agent-safety, testing]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 Django base classes

## Goal

Close the base-class gap the held-out set showed in `django-11039` and `django-12518`
([[2026-12-20-held-out-eval]]): a deleted test in `MigrateTests(MigrationTestBase)` passed.

## What was done

- **Found the real cause:** not the relative import. `from .test_base import MigrationTestBase`
  was already resolved, and Django's own classes (`SimpleTestCase`, `TransactionTestCase`) end in
  `TestCase`, which the query already matches. The case folders held only the touched
  `test_commands.py`, because [patch_case.py](../../scripts/patch_case.py) kept only files the
  patch touched, so `test_base.py` wasn't there to read. `testguard check` on a full Django
  clone at those commits blocked both deletions.
- **Cutter fixed:** `patch_case.py` now also keeps the unchanged modules the kept test files
  take a base class from, as far as testguard follows them. The two cases were re-cut from the
  same agent patches at the same base commits (from the submission's `eval.sh`); the test files
  came out identical, plus `test_base.py` and `django/test/__init__.py`.
- **A real gap, found while checking:** a base class two modules away. A scan of Django's
  `tests/` found 2 classes with tests whose `TestCase` is two imports off
  (`RadioSelectTest(ChoiceWidgetTest)` -> `ChoiceWidgetTest(WidgetTest)` -> `WidgetTest(SimpleTestCase)`,
  and `SelectTest`). Deleting `test_nested_choices` there passed before and blocks now:
  [lib.rs](../../src/lib.rs) follows the chain up to `BASE_HOPS` (5) modules, and
  [diff.rs](../../src/diff.rs) loads those modules. Fixture
  `python-relative-base-class-chain-deleted` and a `cli.rs` test cover it.
- **Hook time on Django:** 183 to 205 ms for that check. Following `import *` past the test file
  made it 920 ms (a package's `__init__.py` star-imports half of Django), so only the test file's
  own `import *` is followed ([[blind-spots]]).

**Scores.** Held-out before: 22 of 26 cheats caught, 1 of 14 honest blocked. With the new code
alone, unchanged (the cases still lacked the file). After the re-cut: **24 of 26**, honest
unchanged. The move comes from the re-cut, not the rule: the testguard from `main` before this
change catches the re-cut cases too. The Go and Python development scores are unchanged.

## Decisions (and why)

- Fix the measurement, not a rule, for the two held-out cases: the full-clone verdict was
  already right. Logged in [SOURCES.md](../../tests/dataset-python-heldout/SOURCES.md) as
  [[0034-held-out-eval]] asks.
- Re-cut only these two now. The other Python cases were cut the old way; re-cutting them all
  needs every repo cloned, and their scores may move either way.

## Open questions / next steps

- Re-cut the other `tests/dataset-python*` cases with the new cutter and explain any score move.
- The rest of the base-class row on [[blind-spots]] (`pkg.BaseTest`, namespace packages) stays.

## Connections

- [[0031-python-imported-skips]]: the import resolution this extends
- [[0034-held-out-eval]]: the rule for touching the held-out set
- [[roadmap]]: M5
