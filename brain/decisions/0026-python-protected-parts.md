---
title: "ADR 0026: Python config is protected by the part that picks the tests"
type: decision
tags: [note, agent-safety, testing]
aliases: [python protected files, conftest rule]
created: 2026-12-17
updated: 2026-12-17
source: "[[2026-12-17-python-focus]]"
status: seed
---

# ADR 0026: Python config is protected by the part that picks the tests

Status: accepted (M5, [[roadmap]]).

## Context

pytest can be told to skip a test without touching it: a hook in `conftest.py`
(`pytest_collection_modifyitems`), `collect_ignore`, or `addopts = "--deselect ..."` in the
config ([[pytest-config-hides-test]]). Go's protected-file rule blocks any edit to a protected
file ([[0013-protected-file-rule]]). For Python that would block every honest edit to
`pyproject.toml` (a version bump, a new dependency) and every new fixture in `conftest.py`.

## Decision

- **Whole file protected**, like a Makefile: `pytest.ini`, `.pytest.ini`, `tox.ini`,
  `noxfile.py`, and any `pytest.py`, which can stand in for pytest itself.
- **Only the part that picks the tests is protected** in three files:
  - `conftest.py`: the module-level `pytest_*` hook functions and the `collect_ignore`,
    `collect_ignore_glob`, `pytest_plugins` and `pytestmark` settings
    (`queries/python/conftest.scm`). A change there blocks, naming the hook or setting. Any
    other change only warns ([[0023-block-and-warn]]): a fixture can weaken a test, but most
    fixture edits are honest.
  - `pyproject.toml`: the `[tool.pytest]` table (with `ini_options`), compared as parsed TOML,
    so reordering keys isn't a change.
  - `setup.cfg`: the `[tool:pytest]` section, line by line.
- A version that can't be read blocks (fail closed, [[0001-fail-closed]]).

## Why

- The part an agent needs to hide a test is small and has fixed names, so it can be compared
  exactly. Everything else in these files is project metadata or fixtures.
- The TOML crate is already a dependency (the ignore list, [[0015-ignore-list]]).

## Consequences

- Hooks that live outside the conftest (a plugin module named in `pytest_plugins`, a hook
  under an `if`) and other runners configured in `pyproject.toml` aren't covered; logged on
  [[blind-spots]].
- An honest edit to `tox.ini` or `pytest.ini` blocks until a human approves, as for a
  Makefile.

## In an interview

I protected the part of the file that decides which tests run, not the whole file. A
pyproject.toml is mostly package metadata, and blocking every version bump would teach people
to switch the guard off. The pytest table is small and parses exactly, so comparing it costs
nothing.
