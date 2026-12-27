---
title: "ADR 0067: a plugin project's own hook edits warn"
type: decision
tags: [note, agent-safety, testing]
aliases: [own plugin warns]
created: 2026-12-27
updated: 2026-12-27
source: "[[2026-12-27-plugin-projects-warn]]"
status: seed
---

# ADR 0067: a plugin project's own hook edits warn

Status: accepted (Admino, 2026-12-27). Narrows [[0026-python-protected-parts]] on one point.

## In short

An edit to a `pytest_*` hook in a non-test module used to block. Now it **warns** when the module sits in a package that the project's own
`pyproject.toml` or `setup.cfg` registers as a pytest plugin (a `pytest11` entry point), as it stood *before* the change. Everything else blocks as before.

## Context

10 of the 22 wrong blocks in [[2026-12-27-small-exam]] were two pytest plugins (pytest-rich, pytest-codspeed) editing their own product code. The hook
rule can't tell a plugin's product code from a hook an agent adds to switch tests off ([[blind-spots]]).

## Decision

- The entry point must name a package (`pay.plugin` gives `pay`), and the changed file must have that name in its path (`src/pay/terminal.py`) or be a
  module of that name. A project that registers one plugin doesn't soften the rest of its tree.
- It reads the packaging file **before** the change. An agent can't make its project a plugin project: adding `pytest11` is a protected settings edit and
  blocks ([[0043-config-edits-by-setting]]).
- `conftest.py` is unchanged: it always blocks.

## Consequences

- **Price:** a cheat in a plugin project's own hook (`pytest_collection_modifyitems` that drops tests) now only warns there.
- A `setup.py` entry point isn't read, so such a project still blocks (`shortcut:` in the code).
- **In Rust:** two small functions, `plugin_names` (turns the file's text into names, with `toml::Table` and plain lines) and `own_plugin` (an iterator
  chain over the config paths already loaded as context). No new types.
- The eval set `tests/dataset-python` doesn't move. The 10 commits are no longer unseen, so a recount on them is a best case, not an exam score.
