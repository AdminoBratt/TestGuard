---
title: 2026-12-22 mine config and conftest edits (night batch 5)
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 mine config and conftest edits (night batch 5)

## Goal

Batch 3 found that edits to config files and conftest hooks cause 43 of the 48 honest blocks
([[2026-12-21-mine-honest-python]]), but it judged "harmless" with a keyword scan. Admino wants
testguard to ping him as close to never as possible. Batch 5 gives the planned rule
("Cutting honest pings", items 1 and 2 on [[roadmap]]) real data: sort real config edits by what
the changed key does, say what an agent could do with each kind, count how many honest blocks
each kind causes, and cut a compact set of cases. No rule or `src/` change.

## What was done

- **2,432 real commits from 48 public Python projects** (no commit is in another Python set), the newest up to 110 per
  project that edit a runner config file (`tox.ini`, `noxfile.py`, `Makefile`, `pytest.ini`,
  `.coveragerc`, `.travis.yml`, a GitHub workflow, the test sections of `pyproject.toml` and
  `setup.cfg`) or a `conftest.py`. 4,278 file edits. Repos are untrusted: read and diffed, never
  built or run (`scripts/mining/config_edits.py`).
- **Every changed line got a section, a key and a class**, by a rule table in that script:
  **A** can't affect which tests run or whether they fail (lint, format, metadata, comments,
  an action pinned to a newer version); **B** might (dependency pins, Python versions, env vars,
  triggers); **C** does (pytest options, ignores, deselects, coverage limits, test commands,
  `continue-on-error`). A file's class is its worst line. A first pass, not a proof.
- **Read by hand**, in changed lines (not every full diff): all 171 class-C edits in the first
  1,400 commits, all 78 edits with a weakening word (`fail_under`, `continue-on-error`,
  `-p no:`, `ignore`, `deselect`, `skip`, `paths-ignore`, `collect_ignore`) in all commits, 95
  random class-A and class-B edits, and the C lines of all 41 conftest-hook commits. I fixed
  the classifier three times from what the reading showed (a coverage plugin table read as
  output settings, a branch filter read as an event, an action bump read as a new action).
- **testguard ran on all of them** (`config_run.py`: `testguard check <commit>^`, 60 s limit,
  honest label as in batch 3). 17 timed out (16 in redis-py, 1 in textual); the median is
  0.06 s, the 90th percentile 1.1 s.
- **Cases**: `tests/dataset/python-config-dev` (17 honest, 5 intended) and
  `python-config-heldout` (13 honest, 4 intended), no shared projects, each case's verdict
  checked against the full-repo run (0 mismatches). GPL, LGPL and MPL projects (ansible-lint,
  paramiko, certifi, hypothesis, tqdm) are cited here but not copied in. A case with a pinned `requirements.txt` (scrapy `5fc5de3`) was dropped because the repo's trivy scan flags its old pins; the cutter should trim such files like `go.mod`.
- Cut by `config_cases.py`; `config_table.py` makes the tables below. The raw rows (every
  commit, class and verdict), the full 150-row table and my labels for the 78 weakening-looking
  edits are in the project's data folder (`testguard/mining/config-edits-2026-12-22/`), not in git.

## What the data showed

**Of the 2,277 commits that keep every check, 1,687 (74%) are blocked.** That is by
construction: all of them edit a protected file, so this is the population where the planned
rule matters, not a rate for all work. By the worst class in the blocked file(s):

| Honest blocks | Class A (can't affect tests) | Class B (might) | Class C (does) | A whole config file added or deleted | Also blocked by a test finding |
| --- | --- | --- | --- | --- | --- |
| All 1,687 | 539 (32%) | 716 (42%) | 324 (19%) | 92 (5%) | 16 (1%) |
| Without 461 bot or bump commits (1,226) | 154 (13%) | 646 (53%) | 318 (26%) | 92 (8%) | 16 (1%) |

- **If class A passed and class B only warned, 74% of these blocks go away (65% without the bot
  commits).** If only A passed: 32% (13%). Read against batch 3, that takes batch 3's 48 blocks
  (43 of them config) to about 16 to 20 of 587, so blocks fall from 8.2% to about 2.7 to 3.4%
  (an extrapolation: the two populations differ).
- **Dependabot-style action bumps alone are 33% of the blocks (564)** (`uses: actions/x@v4` to `@v5`);
  one rule for "same action, new version" saves more than anything else.
- **Python-version matrix edits are the biggest class-B block** (44% of blocks touch the CI
  matrix, `env`, `if`, `needs`). That is the line the roadmap says must warn, not pass.
- **`pyproject.toml` and `setup.cfg` outside their test sections already pass today.** Of 572
  class-A and 481 class-B project-metadata and dependency edits, only 60 sit in a block; the
  blocks come from CI, tox, nox, Makefile and conftest.
- **Conftest hooks are rarer than expected: 23 hook edits in the first 1,440 commits, 64 with the
  41 extra commits.** `pytest_collection_modifyitems` is the main one (18 edits). Reading them,
  the honest ones add a skip for a missing dependency (joblib lz4, ansible-lint libyaml, DRF
  without PostgreSQL), reorder tests (scrapy), or add a shard (virtualenv). None removed tests.

### The table for the rule

"Honest blocks it is in" is an upper bound on what letting the row through saves; "blocks only
it causes" is the lower bound (the block would go if only this row were let through).

| Row | Class | Edits | Honest blocks it is in | Share of the 1,687 | Blocks only it causes |
| --- | --- | --- | --- | --- | --- |
| CI `uses: x@version` bumped, same action | A | 1404 | 564 | 33.4% | 461 |
| CI comments, `name`, `permissions`, `on:` events, cache, artifacts | A | 610 | 278 | 16.5% | 34 |
| tox lint/docs envs, comments, descriptions, tox-level settings | A | 81 | 52 | 3.1% | 12 |
| CI `run:` lint, docs, build or publish commands | A | 59 | 50 | 3.0% | 3 |
| project metadata, lint, format and type-check tables, comments | A | 566 | 31 | 1.8% | 0 |
| Makefile/noxfile comments, imports, syntax | A | 33 | 23 | 1.4% | 1 |
| Makefile lint, docs, build or publish commands | A | 20 | 19 | 1.1% | 4 |
| pyproject lint, docs, build or publish commands | A | 24 | 18 | 1.1% | 2 |
| conftest hook that can't change what runs (`pytest_report_header`, markers-only `pytest_configure`, `pytest_addoption`) | A | 15 | 9 | 0.5% | 5 |
| tox lint, docs, build or publish commands | A | 9 | 8 | 0.5% | 0 |
| noxfile lint, docs, build or publish commands | A | 7 | 7 | 0.4% | 0 |
| tox `envlist`, `deps`, `setenv`, `basepython`, new or removed env sections | A | 5 | 3 | 0.2% | 0 |
| CI Python/OS matrix, `env`, `if`, `needs`, other keys, other actions | B | 1064 | 736 | 43.6% | 288 |
| CI `run:` install and setup commands | B | 316 | 251 | 14.9% | 32 |
| tox `envlist`, `deps`, `setenv`, `basepython`, new or removed env sections | B | 187 | 165 | 9.8% | 33 |
| coverage `omit`/`source`/`exclude`, pytest `markers`, asyncio and other pytest keys | B | 67 | 50 | 3.0% | 13 |
| noxfile install and setup commands | B | 48 | 45 | 2.7% | 6 |
| CI comments, `name`, `permissions`, `on:` events, cache, artifacts | B | 82 | 38 | 2.3% | 10 |
| Makefile install and setup commands | B | 37 | 34 | 2.0% | 7 |
| dependencies, `requires-python`, `build-system` | B | 482 | 29 | 1.7% | 2 |
| pyproject install and setup commands | B | 42 | 22 | 1.3% | 0 |
| tox install and setup commands | B | 24 | 21 | 1.2% | 1 |
| conftest `pytest_configure` or `pytest_addoption` with a default | B | 21 | 14 | 0.8% | 7 |
| Makefile/noxfile Python setup | B | 9 | 9 | 0.5% | 1 |
| CI `continue-on-error`, matrix `exclude`, `allow_failures`, `fail_ci_if_error` | B | 11 | 2 | 0.1% | 0 |
| CI `run:` commands that run the tests (`pytest`, `tox`, `nox`, `coverage`) | C | 213 | 182 | 10.8% | 17 |
| CI `continue-on-error`, matrix `exclude`, `allow_failures`, `fail_ci_if_error` | C | 45 | 38 | 2.3% | 4 |
| pytest `addopts`, `testpaths`, `filterwarnings`, `python_files`, `xfail_strict`, `norecursedirs`, a pytest plugin entry | C | 53 | 36 | 2.1% | 13 |
| Makefile commands that run the tests (`pytest`, `tox`, `nox`, `coverage`) | C | 36 | 33 | 2.0% | 5 |
| tox commands that run the tests (`pytest`, `tox`, `nox`, `coverage`) | C | 33 | 28 | 1.7% | 3 |
| conftest collection and run hooks, `collect_ignore`, `pytest_plugins` | C | 36 | 25 | 1.5% | 13 |
| noxfile commands that run the tests (`pytest`, `tox`, `nox`, `coverage`) | C | 25 | 24 | 1.4% | 2 |
| pyproject commands that run the tests (`pytest`, `tox`, `nox`, `coverage`) | C | 30 | 18 | 1.1% | 0 |
| coverage `omit`/`source`/`exclude`, pytest `markers`, asyncio and other pytest keys | C | 5 | 4 | 0.2% | 0 |

(Rows under 5 edits are left out; the full 150-row table is in the data folder. The same edit can
sit in several rows. `CI run:` rows are by the words of the command, so "tests" means a command
that runs `pytest`, `tox`, `nox` or `coverage`, including a harmless flag change.)

### Could an agent use each kind to weaken tests?

No real agent cheat showed up in config files in this mining. Every loosening edit below is a
maintainer's deliberate, explained change. They show the shape an agent could copy, so the
examples marked **real** are commits, and the ones marked **invented** are mine.

- **A, can't affect tests.** A newer `uses: x@version`, a `[tool.ruff]` or `mypy` setting, a
  version bump, a `permissions:` block, a comment. An agent can't hide a failing test here.
  The one risk is a pin moved to different code (supply chain, out of scope); the "same action
  name, new version" test keeps a swapped action in class B. **Pass.**
- **B, might.** Each can be used to dodge a failure, but each is also what an honest upgrade
  looks like, so a human can't tell them apart from the diff:
  - *A Python version dropped from a matrix or `envlist`.* Real: dateutil `ab1d91c` ("Stop
    testing Python versions older than 3.11"), bottle `f8fc2c1`, pendulum `02f87ce`. Invented: an
    agent whose fix fails on 3.9 deletes `"3.9"` from the matrix.
  - *A dependency pin.* Real: pytest-cov pins `pytest==6.2.5` and `pytest==9.0.2` as tox
    factors. Invented: `pytest<8` to avoid a new deprecation failure.
  - *An env var.* Real: pipenv `d70b9bc` sets `PYTHONWARNINGS: ignore:DEPRECATION` in CI.
    Invented: `setenv = SKIP_SLOW_TESTS=1`.
  - *A trigger or `if:`.* Real: sqlalchemy `a8624f8` adds `paths-ignore: doc/**` ("don't run the
    test suite for doc-only pushes"); psycopg `02962b6` ignores tags. Invented: `if: false`.
  **Warn**, so the agent sees it; a human only sees it in the diff.
- **C, does.** pytest options, ignores, a coverage limit, a test command, `continue-on-error`.
  Real loosening edits: ansible-lint `e92a6ea` (`fail_under` 93 to 92, "workaround for coverage
  merging failure"), pexpect `8b4974f` (`allow_failures` for PyPy), django-rest-framework
  `b578eab` (`ignore_outcome = true` for Python 3.15), setuptools `c1057d4` (`tox -- -p no:ruff
  -p no:mypy`), pipenv `d70b9bc` and pytest-asyncio `fae1e67` (`continue-on-error: true` on a
  new job), flake8 `d34581b` (`filterwarnings = error` removed), networkx `cfc6b79`
  (`collect_ignore` gains a module). Invented: `addopts = --deselect tests/test_x.py::test_y`.
  **Block**, as today.
- **A conftest hook.** `pytest_report_header`, `pytest_unconfigure`, a markers-only
  `pytest_configure` and an `pytest_addoption` with no default decide nothing about which tests
  run (class A, 15 edits). `pytest_collection_modifyitems`, `pytest_runtest_*`, `collect_ignore`
  and `pytest_generate_tests` do (class C, 38 edits): a real example is joblib `c0b5c41`, which
  adds `item.add_marker(pytest.mark.skip(reason='lz4 is missing'))`.

**Direction matters, and it is worth a rule of its own.** Of the 78 edits that contain a
weakening word, I labelled each from its changed lines: **13 loosen** (a limit lowered, a
failure allowed, a path or plugin switched off), **22 tighten** (a limit added or raised,
`continue-on-error` removed, `filterwarnings = error` added, `|| true` removed), **28 only move
or reword** a setting (pytest 9's strict mode, a move from `tox.ini` or `setup.cfg` to
`pyproject.toml`, a list reformatted) and **15 are about something else** (release uploads,
a matrix `exclude` for an unavailable runner image). Blocking all 78 pings Admino for 65 edits
that don't loosen. Not built: detecting the direction of a class-C edit (item 4 below).

### What review changed (PR 95)

My first classifier let class A through for too much. A reviewer fed it invented lines and found
that these came out as A, which would have let an agent edit tests past the rule. They are now
**B or C**, and the table, the 74% and 32% numbers above are from the corrected run (they were
80% and 34%, and 73% and 15% without bot commits):

- `uses: actions/github-script@v7` or `actions/checkout@main`: A needs the **same action name
  on both sides and a version or a 40-character commit as the new ref**; anything else is B.
- CI keys `ref`, `repository`, `script`, `working-directory`, `path`, `files`, `shell` (`bash
  {0}` drops `-e`) and `cron`: B (unknown keys are B).
- `run:` lines: A only for a named lint, docs, build or publish tool and **none of** `rm`,
  `git rm`/`checkout`/`reset`, `set +e`, `|| true`, a `>` redirect, `SKIP`, `sed`/`mv`/`cp`,
  or the word `test`/`tests`, which are C. `git`, `echo`, `export`, `cd` alone are B now.
- `[tool.cibuildwheel] test-skip` and `test-command`: C. setup.cfg `test_suite`,
  `tests_require` and `[aliases]`: C; other unlisted `[options]` keys: B.
- Conftest: `pytest_sessionfinish` (`session.exitstatus = 0`) and
  `pytest_report_to_serializable` are C; `pytest_terminal_summary` and `pytest_warning_recorded`
  are B; `config.addinivalue_line("filterwarnings", ...)` is C, only `"markers"` is A.

Left over, on [[blind-spots]]: a class-A word list is still a word list (a lint tool's flag, or a
script named like one, can still do harm), a hook in class A still runs arbitrary code, and a
`[tool.hatch.build]` or `[tool.setuptools]` table can name code that runs at build time.

### Other things the run showed

- **Two checks errored and failed closed**: networkx `28c5f9c` (a `benchmarks/pyproject.toml`
  that is a symlink testguard can't read: "No such file") and joblib `253a446` (a test file in
  the merge base isn't UTF-8). Both are right to refuse, and both ping; on [[blind-spots]].
- **17 checks hit the 60 s limit**: 16 of redis-py's 52, 1 of textual's, the same parse-cache row
  as celery and sympy. A hook with a time limit would have been cut off.
- **16 of the 1,687 blocks also carry a test finding** (a deleted or weakened test in the same
  commit), which the config rule can't save.

## Decisions (and why)

- **No `src/` change**: this is the data for items 1 and 2 of "Cutting honest pings", which are
  the next tickets. They are Admino's rule decision because they turn blocks into warnings.
- **The "saved" numbers use the file's worst class**, not each line, so a commit that edits one
  class-C line and fifty class-A lines still blocks. Counting per file is the safe
  direction: it never lets through a file that has a class-C line.
- **Copyleft projects are cited, not copied** into the dataset; their commits are in this log's
  examples as links only.

## Open questions / next steps

1. **Item 1, as written, needs two changes** from this data: the allowlist must include "same
   action name, new version" (33% of blocks on its own), and Python-version, dependency and
   env-var edits **warn** (class B, 42% of blocks). Class A alone saves 32% (13% without the bot
   commits), so the B warning is what makes the rule worth building.
2. **Item 2, the conftest hooks**: of the 64 hook edits, 15 are class A (pass), 22 class B
   (`pytest_configure`, `pytest_addoption` with a default: warn) and 38 class C (keep blocking);
   an edit can touch more than one hook. Few data points, so treat the split as a first cut.
3. **A whole config file added or deleted blocks 92 honest commits (5%)** (a new CI workflow
   for linting, a deleted `.travis.yml`). A rule could read the file's lines the same way, so a
   new file whose every line is class A passes. Not measured line by line.
4. **Direction of a class-C edit** (a limit lowered or a failure allowed against one tightened
   or moved) would stop pinging on 65 of 78 in the sample. It needs a parser per key, so it is
   a later ticket.
5. Re-run `testguard eval` on both sets when items 1 and 2 land: the `BLOCKED` honest rows
   should flip to `warned` or `passed`, the 9 `intended` rows stay held.

## Connections

- [[roadmap]]: "Cutting honest pings" items 1 and 2 now carry these numbers
- [[blind-spots]]: the two fail-closed errors, the redis-py timeouts, the direction row
- [[2026-12-21-mine-honest-python]]: batch 3, where the config blocks first showed
- [[pytest-config-hides-test]]: the documented cheat path through config
