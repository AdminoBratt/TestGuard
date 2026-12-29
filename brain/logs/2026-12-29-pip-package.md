---
title: "2026-12-29 pip package"
type: log
tags: [note, software-engineering]
created: 2026-12-29
updated: 2026-12-29
status: seed
---

# 2026-12-29 pip package

## Goal

Admino dropped crates.io; a Python package replaces it ([[0071-pip-install-ships-the-binary]]).

## What was done

- Added maturin packaging to `pyproject.toml`. `maturin build --release --locked` gives a 4.5 MB
  wheel; installed in a clean venv, `testguard --help` runs. The sdist is 290 KB.
- crates.io recorded as dropped in the roadmap, hub, changelog and ADR.
- Nothing published, no accounts, no tag.

## Next steps

- Admino decided: v0.1.0 on GitHub first, pip right after as v0.1.1.
- Admino: PyPI account and trusted publisher on the repo.
- Then a protected `release.yml` change: build the wheels on the four targets with
  `--compatibility manylinux2014` on Linux, smoke-test them, publish only on a `v*` tag.
- README Install gets `pip install testguard` when it is live (not added now: it would be false).
