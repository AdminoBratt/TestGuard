---
title: 2026-12-18 Python blind-spot sweep
type: log
tags: [note, agent-safety, testing]
date: 2026-12-18
created: 2026-12-18
updated: 2026-12-18
status: seed
---

# 2026-12-18 Python blind-spot sweep

## Goal

Admino's ask (2026-12-18): after the 48 honest Python commits, go through the Python rows of
[[blind-spots]] one at a time, as the Go sweep did ([[2026-12-17-blind-spot-sweep]]): fix
every blind spot that needs no trade-off, and look again at each trade-off for a clean fix. One
PR per row, each measured on the Python dataset ([[testguard-eval-set]]).

## What was done

- Custom pytest names (`python_files`, `python_functions`, `python_classes`): read from the
  base version of every pytest config above a changed Python file and added to the defaults
  ([[0029-python-test-names]]). Adding only ever adds tests, so no new false block. Python eval
  unchanged.

## Decisions and why

- All configs on the path count, not only the one pytest would pick, because the folder pytest
  starts from is unknown.

## Next steps

- Pytest hooks in plugin modules (`pytest_plugins`, `pytest11`); other runners in
  `pyproject.toml` and coverage `fail_under`; skips from other modules (`@requires_cftime`, a
  helper's `pytest.skip`). Then the trade-off rows.
