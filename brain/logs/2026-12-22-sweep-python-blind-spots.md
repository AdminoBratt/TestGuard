---
title: 2026-12-22 sweep the Python blind spots
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 sweep the Python blind spots

## Goal

Re-test the Python rows on [[blind-spots]] after PRs 101 to 107, look for new holes in what those
PRs added, and fix what has no trade-off, starting with the skip mark kept in a variable that the
second honest mining round found.

## What was done

- Wrote about 120 small before/after cheats and ran each through testguard and through real pytest
  9.1.1. In the first batch of 67, 48 passed without a message.
- Fixed the ones that are facts about Python ([[0047-code-that-checks-nothing]]): named skip
  marks, swallowed failures, code that never runs, tests turned into something pytest doesn't run,
  other spellings of a skip, skips as a module loads, and pytest 9's `pytest.toml`.
- The review found live checks counted as swallowed: a retry loop, a flag, `pytest.fail()` under
  `except Exception:`, another library's `Exception`. They count again, with a fixture.
- Nine new fixtures, and a test through git for a package's `__init__.py`.
- Compared with `main` on 351 real release pairs from PyPI: 782 fewer blocked tests and 4 new
  ones. The 4 (one in paramiko, three in pydantic) gained a real skip that used to be masked.
- Rows re-tested: `from . import check` is fixed; the base class row is now only about modules
  outside a tests folder; the false block on a new named mark is gone. The trivial `assert 3 < 4`
  blocks. Nine new rows for what has a trade-off.
- Timed the 9-minute hook limit on a whole sympy release as one diff: 22.2 s on four cores and
  34.5 s on one.

## Decisions (and why)

- The checks: [[0047-code-that-checks-nothing]].
- **The hook limit stays at 540 s.** At 34.5 s on one cloud core, 120 s leaves too little room for
  a slow laptop, and running out of time blocks honest work.
- `python-skip-mark-added/expected.txt` changed from 2 skips to 1 for three tests: they have one
  skip each, and the second was a mark defined next to them that they don't use. All still block.

## Open questions / next steps

- **Next ticket: expected values behind a name.** `expected = 5` changed to `4`, a module constant
  or a `parametrize` value passes without a warning, though it is the most common cheat in the
  mined agent patches when written in the check itself. Warn only, and measure the noise on the
  honest sets first. On [[roadmap]].
- After that, by how likely an agent is to do it: a mock of the code under test, and a check moved
  under a new `if`.
- Lower the hook limit after the speed pass and a timing on Windows.
- The probes are in the project files, `testguard/mining/python-sweep-probes-2026-12-22/`.

## Connections

- [[0047-code-that-checks-nothing]]: the decision
- [[blind-spots]]: the rows
- [[2026-12-22-count-helper-checks]]: the helper counting this probed
