---
title: 2026-12-21 mined skip helpers
type: log
tags: [note, agent-safety, testing]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 mined skip helpers

## Goal

Mine real commits with test config edits and new skip helpers, which no dataset had
([[2026-12-21-moved-into-class]]), and fix the false blocks that open no blind spot.

## What was done

- Ran `testguard check` on 1,800 recent commits that touch Python or test config: 250 each from
  click, attrs, httpx, tox, pluggy, rich and black, 50 from xarray (cut short by a time limit).
  No run errored. 256 blocked. That is not a false-block rate: many of them delete or skip tests
  on purpose, and maintainers edit config far more than a coding agent does.
- A first scan was thrown away: it hid failed checkouts and timeouts, and reported no blocks in
  httpx, where 3 of 6 commits checked by hand did block.
- What blocked (commits with it / with nothing else): `tox.ini` 97 / 51, a deleted test 83 / 72,
  CI files 72 / 18, `pyproject.toml` settings 20 / 7, lost assertions 20 / 14, gained skips
  14 / 12, conftest hooks 8 / 5, `setup.cfg` 7 / 5, `.coveragerc` 6 / 4.
- Fixed: a new skip helper or mark no longer counts for tests that can't reach it
  ([[0028-python-skips]]). On the 256 blocked commits, findings went from 1,123 to 657 (black
  acd6198: 164 to 3), none were added, and 3 commits stopped blocking. So it mostly cuts noise;
  a test that uses the new helper still blocks.
- Fixtures: `python-skip-helper-unused-by-old-tests` (passes), `python-skip-helper-used-by-one-test`
  (one finding) and `python-skip-helper-reaches-all` (seven files where the helper or a hidden skip
  still blocks). Scores of the other three datasets didn't move.
- New set `tests/dataset/python-pings/`: 11 of the mined commits.

## Decisions (and why)

- The new cases are apart from `tests/dataset-python/`, whose commits were picked without looking
  at verdicts. Mixing in commits picked for blocking would spoil its false-block rate.
- They sit under `tests/dataset/`, which `testguard.toml` and pytest already ignore as eval data. In a
  folder of its own, their copies of `tox.ini` and `setup.cfg` would each need an approval.
- Skipping existing tests on some platform is labelled `intended`, as xarray 01e7d9b was.
- `tox.ini` is left for its own PR: it needs a new rule with a trade-off to settle.

## Open questions / next steps

- `tox.ini`: of the 51 commits it alone blocked, 24 change an env that shows a test runner, 15 change
  the env list or shared settings, 9 change an env with no visible test runner, 2 only comments and
  1 only `[flake8]`. The last 12 are the candidates; the plan and its trade-off are on [[blind-spots]].
- Version bumps in CI files alone blocked 18 commits; still a human's call ([[0013-protected-file-rule]]).

## Connections

- [[blind-spots]], [[roadmap]], [[0028-python-skips]], [[testguard-eval-set]]
