---
title: 2026-12-22 mine Python data, round 2 (honest pings on today's main, 34 fresh projects)
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 mine Python data, round 2

## Goal

PRs 101 to 106 changed the rules since night batch 3 ([[2026-12-21-mine-honest-python]]), so its
8.2% honest-block figure was out of date. Re-measure today's `main`, then measure on projects no
earlier batch used, rank what still pings honest work and what still gets through. Data and brain
text only: no change to `src/` or `testguard.toml`.

## What was done

Measured at `main` e7c507d; PR 103 (checks counted through helpers) landed after, so re-run before quoting these as today's numbers.

- **Re-measure**: `testguard check <sha>^` with `main` at `e7c507d` on the same 19 projects as
  night batch 3 (729 commits, the 587 labelled `keeps` by `honest_scan.py`).
- **Fresh projects**: 34 Python projects in no earlier honest-commit batch (geopandas, statsmodels, bokeh and seaborn were used before for release-pair or cheat mining; checked by name against `brain/`,
  `tests/dataset*` and the mining folder): coveragepy, pyflakes, tenacity, cachetools, Python-Markdown,
  prompt-toolkit, ipython, django-debug-toolbar, yarl, multidict, websockets, python-socketio,
  flask-sqlalchemy, wtforms, babel, sentry-python, docker-py, scikit-image, statsmodels, seaborn,
  pyjwt, authlib, responses, faker, pyparsing, sortedcontainers, jedi, bokeh, geopandas, apscheduler,
  rq, pytest-django, tablib, tortoise-orm. The newest 40 commits that touch a test file in each:
  **1,360 commits**, labelled by `honest_scan.py` before testguard ran. No timeouts; median 0.20 s,
  90th percentile 0.51 s, slowest 4.4 s (the speed fix of [[2026-12-22-python-parse-cache]] holds).
- **Read**: the changed lines of **105 of the 1,360** (7.7%): all 49 commits labelled `keeps` that
  testguard blocks (reason plus the config or test diff), 14 of the 126 `changes` blocks, 24 of
  the 154 `keeps` warnings, the 17 `changes` commits that dropped a test name yet passed or warned
  (all renames, splits or ports) and the 22 skip-word additions near an existing test. The other
  **1,255 carry only the mechanical label** (honest or "changes"): no human read them, and `keeps`
  can be wrong (night batch 3 found two). The 587 re-measured commits were not re-read.
- Raw data and scripts: `testguard/mining/honest-round2-2026-12-22/` in the project files.

## What the data showed

**Honest commits that testguard pings** (`keeps` label, one reader's labels):

| Set | `keeps` commits | Clean | Warned | Blocked |
| --- | --- | --- | --- | --- |
| Night batch 3 on today's main | 587 | 448 (76.3%) | 107 (18.2%) | **32 (5.5%)**, was 48 (8.2%) |
| 34 fresh projects | 1,147 | 898 (78.3%) | 200 (17.4%) | **49 (4.3%)**, 5 of them intended |

Of the fresh 49 blocks, I read 44 as honest (3.8% of 1,147) and 5 as intended changes
(a test disabled with `return`, a deleted Cython test, a skip on a missing curve, a pyparsing
test turned off "for now", benchmarks added to `--ignore`): those blocks are correct. The 1,360
commits also hold 126 `changes` blocks (a test deleted, checks lost, a skip added). Of 14 read,
12 were intended edits and 2 honest (a test renamed with another added, assertions moved into a
helper). Nothing was blocked for a timeout or a crash.

**What still causes honest blocks** (commits; fresh set / batch 3; smallest fix that helps):

| # | Cause | Fresh | Batch 3 | Smallest fix |
| --- | --- | --- | --- | --- |
| 1 | `tox.ini` or `Makefile` edit | 17 | 17 | A tox command line whose only change is the Python factor list (`py3{8,9}: pytest` to `py3{10,11}: pytest`), a `{posargs}` added, and a Makefile target or variable that isn't a test command (a docs target, `TEST_API_VERSION`) warn or pass. Read tox factors in `config_edits.rs`; a Makefile line is judged by whether its target runs `pytest`. This is item 7 of "Cutting honest pings" |
| 2 | CI workflow edit | 12 | 11 | The blocking part is a Python version list or action swap sitting inside a `run:` or `env:` value with a test command nearby (a new `uv`, `ruff` step, `py310` to `py311`). Warn when the test command text is unchanged |
| 3 | A pytest plugin's own source (`pytest_django/plugin.py` 7, `jedi/plugins/pytest.py` 1) | 8 | 0 | The hook rule fires on any file that defines `pytest_*` hooks; run it only for `conftest.py`, and warn for a plugin module. Trade-off: a cheat inside a plugin project's own hook (`pytest_collection_modifyitems` deselecting) then warns, not blocks |
| 4 | `conftest.py` hook edit | 7 | 2 | Warn when a hook only gains a `collect_ignore_glob` for a missing optional package, or a marker, or a typed helper (scikit-image, multidict, apscheduler `# noqa`). Smaller: a comment-only change to a hook (`# noqa: ASYNC109`) should pass |
| 5 | `pyproject.toml` or `setup.cfg` test settings | 6 | 7 | `filterwarnings = ignore:<one message>` added (seaborn, scikit-image) and `asyncio_mode = "auto"` warn: they hide a warning or add a plugin option, not a test |
| 6 | Skip count up on an honest edit | 4 | 2 | A test renamed while a same-named test exists above it (sortedcontainers, duplicate names); `pass` to `return` in an `except ImportError` (jedi) is arguably intended |

Fixing rows 1 and 2 alone clears 23 of 49 fresh blocks and 18 of 32 re-measured ones; rows 1 to
4 clear 38 and 20; rows 1 to 5 clear 44 and 27, leaving 5 and 5 (0.4% and 0.9% of honest commits;
a commit with several causes needs all of them fixed).

**Warnings**: 17% of honest commits warn, 77% of those for "changed what an assertion checks".
Of 24 read, 17 are the expected value changing with the behaviour or a refactor, 5 are intended
(a timing bound 5 ms to 10 ms, an exception widened to its parent, an upstream data update) and 2
look honest but read worse than they are: `intnum == 40` split into `obj is not None` plus
`obj.intnum == 40` (tortoise-orm) shows "before: value check, now: `is not None`" though the value
check is still there. Splitting an assertion into a None-guard and the original is common in typed
code; matching the old assertion against the new ones before warning would remove them.

**Weakenings that get through**: none found among the commits read or scanned (the 105 read and the 83 `changes`
passes and warns: new tests with `skipif`, renames, ports). The 1,255 labelled only mechanically were not read, so this is a floor, not a rate. One hole
showed up on the way and reproduces on a four-line file: **a skip or xfail mark kept in a
variable and applied by name passes silently** (`skip_it = pytest.mark.skip(...)` already in the
file; `@skip_it` added to a test, or `pytestmark = skip_it`: exit 0, no warning). Real case:
scikit-image `0bb4967` adds `@xfail_without_pywt` to two existing tests (an honest xfail for a
missing package, labelled intended). The same skip written out in place blocks. Smallest fix:
resolve a decorator or `pytestmark` name to a module-level assignment of a skip, skipif or xfail
mark in the same file or an imported one, and count it as that mark. On [[blind-spots]].

## Decisions (and why)

- Fresh set = newest 40 per project, not a random draw, same as batch 3, so the two are comparable.
- A blocked `keeps` commit counts as a false block only if I read it as honest. Fixes are ranked by
  commits, not by projects, so one project with many releases (tox, CI) weighs more.
- No fixture or `tests/dataset/` change in this PR: nothing here is a case a rule must be pinned on
  yet. The fixes above go in their own PRs with cases cut from the folder's rows.

## Open questions / next steps

- Build the five fixes in the ranking, one PR each; rows 1 and 2 first (23 of 49 and 18 of 32 alone).
- Fix the skip-alias hole (rule 0028 plus a fixture) and add a held-out case from
  `scikit-image@0bb4967`.
- Mine again after those land; the held-out sets stay free of the 34 projects above only if no
  fix is tuned on them: use the batch 3 projects for tuning, these 34 for the next check.

## Related

- [[2026-12-21-mine-honest-python]], [[2026-12-22-config-edit-rule]], [[0043-config-edits-by-setting]]
- [[blind-spots]], [[roadmap]]
