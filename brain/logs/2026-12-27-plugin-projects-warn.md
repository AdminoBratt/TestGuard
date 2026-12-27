---
title: 2026-12-27 plugin projects warn
type: log
tags: [note, agent-safety, testing]
date: 2026-12-27
created: 2026-12-27
updated: 2026-12-27
status: seed
---

# 2026-12-27 plugin projects warn

## Goal

The one fix before the release that Admino chose after [[2026-12-27-small-exam]]: stop the 10 wrong blocks (of 22) from projects that are pytest plugins.

## What was done

- [[0067-own-plugin-hooks-warn]]: a hook edit in a package the project registers as a `pytest11` plugin warns. `src/rules.rs`, two fixtures
  (`python-own-plugin-hook-warns`, `python-other-package-hook-blocks`).
- `tests/dataset-python` score unchanged. Fixture suite green. `a_clean_filter_cant_hide_a_python_edit` fails in this container with and without the change.

## Numbers

- **The 10 wrong blocks:** run with the old and new build on the commits themselves: **10 of 10 warn** (pytest-codspeed 4, pytest-rich 6). A first version cleared only 4: pytest-rich's `setup.cfg` entry has a leading space (`    rich = pytest_rich.plugin`). Fixed, with a `setup.cfg` fixture. Best case, not an exam score: they are no longer unseen.
- **Known cheats:** the fixed set of 643, old build against new: 245 / 229 / 169 (blocked / warned / silent) both, **none moved**. The 17 real agent patches: none moved. `tests/dataset-python` and `-heldout` scores unchanged. This is no proof that cheats in plugin hooks are caught: the set holds none ([[blind-spots]]).

## Next steps

- The README numbers wait for the recount (PR 170).
