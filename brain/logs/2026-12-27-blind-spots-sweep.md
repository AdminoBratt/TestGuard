---
title: 2026-12-27 blind spots sweep before the release
type: log
tags: [note, agent-safety, testing]
date: 2026-12-27
created: 2026-12-27
updated: 2026-12-27
status: seed
---

# 2026-12-27 blind spots sweep before the release

## Goal

One last read of [[blind-spots]] against `main` at `76bf418`, before the first release.

## What was done

- Read all open rows and known false blocks. The exam's misses and wrong blocks ([[2026-12-27-small-exam]]) and the rows from [[2026-12-27-silent-python-cheats]] are all on the page.
- Scored the 643 cheats of `tests/loopset/` with the current build to compare the "silent" and "warn" claims. The page's wording matches where I checked.
- Removed the rows that only came from Go ([[0066-python-only]]): the `f.Add` fuzz seeds row and the toml false block. The rename row stays, marked as seen in the old Go set.
- **Probed rows against the build:** about 60 of the page's open rows, with 80 small before/after repos run through `testguard check` (the scripts are in `testguard/mining/blind-spots-sweep-2026-12-27/` in the project files). Controls (a deleted test, a dropped assert, a skip) block as expected.
- **Wrong or out of date, fixed:** the no-op `assert_ok(x): print(x)` helper row is deleted (it blocks as a lost assertion now); a log call in an `except AssertionError` blocks; a plain `tests/pay.py` warns as a stand-in; `result = 5` before a check warns when the check's text changes; a `conftest.py` fixture edit warns generically, a test-file one is silent.
- **Not tested:** the speed and Windows rows, git state and approval bypass rows, CI-file and tox/nox/Makefile rows, the hardcoding row's every form, import-path and metaclass forms, rows that need a real project (mined honest commits), and the pytest-plugin rows. Their claims come from the older logs.
- Left the pytest-plugin rows (the `pytest_*` hook rows) alone: another thread changes that rule and updates them.

## Next steps

- After the plugin change, check the two plugin rows say "warn".
