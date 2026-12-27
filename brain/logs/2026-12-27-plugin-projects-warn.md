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

## Next steps

- Recount the 28 blocks on a fresh build (pytest-rich and pytest-codspeed should warn); not an exam score, since they are no longer unseen.
- The README numbers wait for the recount (PR 170).
