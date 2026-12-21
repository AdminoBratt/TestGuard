---
title: 2026-12-21 a test moved into a class
type: log
tags: [note, agent-safety, testing]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 a test moved into a class

## Goal

Admino wants testguard to ping a human as close to never as possible. This thread cut Python false blocks.

## What was done

- Read what blocks honest Python changes. Of the 5 of 48 training blocks, 4 are pytest's own repo (`src/_pytest` is protected, [[0026-python-protected-parts]]) and 1 is a check folded into a narrower `pytest.raises` (flask f2ef7a5). The held-out block was sympy-21055: a function test rewritten as a `unittest` method, so its id changed and it counted as deleted.
- Fixed that one: `rules::moved` pairs one gone id with one new id of the same last name in the same file ([[0025-python-test-identity]]). Lost assertions and added skips are compared on the pair, so moving a test and weakening it still blocks. Fixtures `python-test-moved-into-class` (passes) and `python-test-moved-into-class-weaker` (blocks). Held-out: 24 of 26 caught, 0 of 14 blocked (was 1). Training set unchanged (16 of 16, 5 of 48).

## Decisions (and why)

- Only this fix. The pytest-config and skip-helper false blocks have no dataset case in either set and every fix I can see trades a blind spot ([[blind-spots]] rows stay as written), so I left them rather than guess.

## Open questions / next steps

- Real data on config edits and skip helpers is missing: mine honest commits that touch `tox.ini`, `pytest.ini` or add a skip helper, then judge fixes (for example, allow a config edit that only changes non-test sections) with fixtures.
- The 4 pytest-repo blocks only hit pytest's own contributors; low value.

## Connections

- [[blind-spots]], [[roadmap]], [[0025-python-test-identity]]
