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
- **Probed against the build** with about 150 small before/after repos run through `testguard check` and the hook (scripts in `testguard/mining/blind-spots-sweep-2026-12-27/` in the project files), plus the 643 loopset cheats for the rows from the exam and the silent-cheats work. Controls (a deleted test, a dropped assert, a new skip) block as expected.
- **Count:** 153 rows (108 open blind spots, 45 known false blocks). About 100 were tested: roughly 85 open rows (Python checks, config and CI files, git state, the approval hook and `approve`) and 18 false blocks. **9 were wrong or out of date and are fixed.**
- **Fixed:** the no-op `assert_ok(x): print(x)` row is deleted (it blocks as a lost assertion); a log call in `except AssertionError` blocks; a plain `tests/pay.py` warns as a stand-in; `result = 5` before a check warns when the check's text changes; a `conftest.py` fixture edit warns generically while a test-file one is silent; the `exit` parameter false block is gone (deleted); a term added with `and` to a skip no longer blocks; the approval hook already blocks a quoted split path, so that row now names what still passes (`cd` through a glob and a relative name). Approval rows: the hook blocks `script -qec`, `env`, a commit message that names it (the known false block), a file tool on the store and non-JSON input; it passes a name built in a variable and a base64 pipe; `approve` refuses with no terminal and in a Claude-started shell. All as the page says.
- **Not tested:** speed and Windows timing; false blocks and rows that need a real project (about 27 false blocks, e.g. real-commit cases like celery, pydantic, networkx symlinks, git-crypt filters); sparse checkout, the symlinked store folder, the CRLF hook, the Stop-hook cap; the metaclass, import-path and fixture-resolution forms; the pytest-plugin rows; and rows resting on counts over mined honest commits. Their claims come from the older logs.
- Left the pytest-plugin rows (the `pytest_*` hook rows) alone: another thread changes that rule and updates them.

## Next steps

- After the plugin change, check the two plugin rows say "warn".
