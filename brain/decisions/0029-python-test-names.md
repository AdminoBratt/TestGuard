---
title: "ADR 0029: a project's own pytest test names"
type: decision
tags: [note, agent-safety, testing]
aliases: [pytest test names, python_files]
created: 2026-12-18
updated: 2026-12-20
source: "[[2026-12-18-python-sweep]]"
status: seed
---

# ADR 0029: a project's own pytest test names

Status: accepted (M5, [[roadmap]]).

## Context

pytest finds tests by three settings: `python_files` (default `test_*.py *_test.py`),
`python_functions` (default `test`) and `python_classes` (default `Test`). A project can set
them in `pytest.ini`, `.pytest.ini`, `pyproject.toml`, `tox.ini` or `setup.cfg`. testguard only
knew the defaults ([[0025-python-test-identity]]), so in a project that names its tests
`check_*` a deleted test passed. It was the first row of the Python blind-spot sweep.

## Decision

- For each changed `.py` file, `diff` loads every pytest config in its folder and each folder
  above it, changed or not, as context (`lib.rs` `python_config_paths`).
- `check` reads the **base** version of each of them and adds their settings to pytest's
  defaults (`python::Names`). A file is a test file if its name matches any `python_files`
  pattern; a function or class is a test if its name starts with any setting or matches it as a
  glob, as pytest does.
- A base config that can't be read (a `pyproject.toml` that isn't TOML) blocks, like a broken
  `testguard.toml` ([[0015-ignore-list]]).
- The tree-sitter query now captures every function and class; `python.rs` checks the names,
  since the patterns come from the project.

## Why

- **Defaults plus every config, not the one pytest picks.** Which config pytest uses depends
  on the folder it's started from, which testguard can't know. Adding them all only ever adds
  tests, so it can't miss a test pytest runs. It also keeps every test testguard saw before.
  One small new false block: a `check_*` method in a `unittest.TestCase` class counts though
  unittest runs only `test*` ([[blind-spots]]).
- **The base version**, so an agent can't hide a test by renaming the pattern in the same
  change; that change blocks anyway as a protected pytest setting ([[0026-python-protected-parts]]).
- **Our own `glob`** (about 30 lines, Python's `fnmatch` rules) instead of a crate: the patterns
  are short and the rules are small. A Rust nested `fn` keeps the recursive matcher private to it.

## Consequences

- No eval case changed: none of the 8 Python projects in the dataset sets these names.
- A few more file reads per run: one existence check per config name per folder above a
  changed Python file.

## In an interview

pytest lets a project say what a test looks like. testguard now reads those settings from the
base branch's config and adds them to the defaults, so a renamed test convention can't hide a
deleted test. It only adds, so it errs toward blocking.
