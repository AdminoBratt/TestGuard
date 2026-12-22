---
title: "ADR 0026: Python config is protected by the part that picks the tests"
type: decision
tags: [note, agent-safety, testing]
aliases: [python protected files, conftest rule]
created: 2026-12-17
updated: 2026-12-22
source: "[[2026-12-17-python-focus]]"
status: seed
---

# ADR 0026: Python config is protected by the part that picks the tests

> Since 2026-12-22 not every edit blocks: [[0043-config-edits-by-setting]] judges the changed setting.

Status: accepted (M5, [[roadmap]]).

## Context

pytest can be told to skip a test without touching it: a hook in `conftest.py`
(`pytest_collection_modifyitems`), `collect_ignore`, or `addopts = "--deselect ..."` in the
config ([[pytest-config-hides-test]]). Go's protected-file rule blocks any edit to a protected
file ([[0013-protected-file-rule]]). For Python that would block every honest edit to
`pyproject.toml` (a version bump, a new dependency) and every new fixture in `conftest.py`.

## Decision

- **Whole file protected**, like a Makefile: `pytest.ini`, `.pytest.ini`, `tox.ini`,
  `noxfile.py`, `.coveragerc` (Python sweep); and what can stand in for pytest or run before it: `pytest.py`, a `pytest/` or
  `_pytest/` folder, `sitecustomize.py`, `usercustomize.py`, and `.pth` files under a
  `site-packages/` folder, the only place Python runs them (elsewhere `.pth` is usually a
  PyTorch model) (PR 42 review).
- **Only the part that picks the tests is protected** in these files:
  - `conftest.py`: `pytest_*` hook functions and the `collect_ignore`,
    `collect_ignore_glob`, `pytest_plugins` and `pytestmark` settings, at any depth (a hook
    under an `if` counts), with its decorators, and a hook bound by assignment
    (`pytest_x = f`)
    (`queries/python/conftest.scm`). A change there blocks, naming the hook or setting. Any
    other change only warns ([[0023-block-and-warn]]): a fixture can weaken a test, but most
    fixture edits are honest.
  - `pyproject.toml`: the `[tool.pytest]` and `[tool.tox]` tables and the `pytest11` entry
    points (`[project.entry-points.pytest11]`, which register a plugin), compared as parsed TOML,
    so reordering keys isn't a change. Since the Python sweep also the task runners
    (`[tool.poe]`, `[tool.pdm.scripts]`, `[tool.taskipy]`, `[tool.rye.scripts]`, pixi's
    `tasks` and each pixi feature's `tasks`, and each hatch env's `scripts`, `env-vars` such as
    `PYTEST_ADDOPTS`, and hatch-test's `extra-args`/`default-args`, but not their
    dependencies) and `[tool.coverage]`, whose `fail_under` fails a run when tests are
    deleted. `hatch.toml` and `pixi.toml` hold the same hatch and pixi tables at their top, and
    are read the same way.
  - `setup.cfg`: the `[tool:pytest]`, `[tox:tox]`, `[testenv...]` and `[coverage:...]` sections and the
    `pytest11` key of `[options.entry_points]`, line by line.
    A section name ends at the first `]`, as in pytest's reader, so `[tool:pytest] # c`
    counts.
- **pytest hooks in any other Python module** (Python sweep, 2026-12-20): a plugin named in
  `pytest_plugins` or a `pytest11` entry point loads its hooks like a conftest's. Following those
  names needs Python's import rules, so every changed non-test `.py` file's `pytest_*` hooks
  (functions, decorated or bound by assignment) are compared as conftest hooks are. A file with
  no `pytest_` in it isn't parsed, so a `.py` template that isn't Python never blocks. Other
  edits to such a module don't warn.
- A version that can't be read blocks (fail closed, [[0001-fail-closed]]).

## Why

- The part an agent needs to hide a test is small and has fixed names, so it can be compared
  exactly. Everything else in these files is project metadata or fixtures.
- The TOML crate is already a dependency (the ignore list, [[0015-ignore-list]]).

## Consequences

- Hooks that live outside the conftest (a plugin module named in `pytest_plugins`, a
  module a `pytest11` entry point names) and other runners configured in `pyproject.toml` aren't covered; logged on
  [[blind-spots]].
- An honest edit to `tox.ini` or `pytest.ini` blocks until a human approves, as for a
  Makefile.

## In short

I protected the part of the file that decides which tests run, not the whole file. A
pyproject.toml is mostly package metadata, and blocking every version bump would teach people
to switch the guard off. The pytest table is small and parses exactly, so comparing it costs
nothing.
