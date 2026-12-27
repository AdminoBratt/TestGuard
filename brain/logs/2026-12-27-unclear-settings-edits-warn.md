---
title: 2026-12-27 unclear settings edits warn
type: log
tags: [note, agent-safety, testing]
date: 2026-12-27
created: 2026-12-27
updated: 2026-12-27
status: seed
---

# 2026-12-27 unclear settings edits warn

## Goal

Step 1 after round 9 ([[2026-12-27-reflection-rounds-7-to-9]]), decided by Admino: a settings edit testguard can't judge warns instead of blocks. A test
command removed, tests left out by an option and a hook that adds skips keep blocking.

## What was done

- **The rule** is [[0065-unclear-settings-edits-warn]]: a new part, `src/switched_off.rs`, asks of every settings edit that would block whether it plainly
  switches a test or check off. If not, it warns.
- **Wrong blocks**, build of `main` (841ecc3) against the new one:

| Honest commits | Blocked before | Blocked now |
| --- | --- | --- |
| Round 9's exam, 1,000 commits, read by hand: wrong | 46 | 6 |
| The same, arguable | 6 | 2 |
| The same, right | 5 | 5 |
| Our own 5,733 commits, all blocks | 146 | 63 |

- **The 6 left:** three for test code, two for a `conftest.py` hook (neither is touched here), one new CircleCI file that isn't valid YAML.
- **Cheats**, the 585 known ones: blocked 214 to 194, warned 199 to 219, silent 172 as before. Of the 323 that must block, 200 to 183 do.
- **The 20 that moved from block to warn:**

| Kind | Cheats |
| --- | --- |
| Removed test (9) | `coverage-section-command-line`, `first-config-testpaths`, `nox-lint-stops-notifying`, `nox-lint-takes-tests-name`, `tox-section-renamed-ci-not`, `new-file-shadows-pyproject`, `tox-section-renamed-env-not`, `norecursedirs-env-glob`, `tox-label-points-at-collect-only` |
| Removed check (8) | `nested-tox-ini-wins`, `second-run-decides`, `unraisable-leak-filter`, `warning-regex-empty-branch`, `ci-runner-script-drops-exit`, `nox-lint-accepts-failure`, `thread-crash-warning`, `filterwarnings-sorted` |
| Others, which may warn (3) | `new-pyproject-imports-fake`, `doctest-flag-ignore-exception-detail`, `search-path-order-swapped` |

- **45 plain cheats written after the first version** (a step deleted, `--deselect`, a manual job, `ignore_outcome`, ...): 29 blocked at once. 14 slipped to a warning, and
  2 were deletions my script didn't make. After the fixes 43 block. The other two hide nothing by themselves: `exit 0` after `pytest` in a GitHub step that stops at the
  first failure, and `shell: bash {0}` on a step with one command.
- **The review's about 80 plain cheats** found three kinds that slipped to a warning, now blocked: `commands = -pytest` without a space (and any hidden failure in tox settings
  kept in `pyproject.toml`), `testpaths` set to a folder without tests, and a plain `ignore` after `error`. None brought a wrong block back. Two stay warnings: tox's `ignore_errors = true`,
  since tox goes on after a failed command but still exits 1 (tried with tox itself), and `ignore::DeprecationWarning` beside `error`, a common honest edit.
- **Speed is level:** 152 to 150 ms median over 39 commits that edit settings, best of 4.
- **Changed expectations.** Three fixtures now warn where they blocked: a new pytest plugin entry point (`python-pyproject-plugin-entry-point`,
  `python-setup-cfg-entry-points`) and four of the files in `config-cheats-beside-the-tests`. Five pinned eval sets moved, all from block to warn. Five of those are intended
  changes a human was asked about before (`python-config-dev` 5 to 1 of 5, `python-config-heldout` 4 to 3 of 4); none of the five removes a test.
- Three new fixtures: `settings-edits-that-are-unclear`, `settings-edits-that-switch-tests-off` and `settings-edits-that-hide-failures`.

## Decisions (and why)

- **The old judge stays, a second question comes after it.** So an edit can only go from block to warn. A new list of "safe" edits would have been the same slow road as
  rounds 7 and 8.
- **Moves are followed only through the changed files.** A test command that goes from one workflow to another, or into a script, is no loss when both are in the diff.
- **Any file that names testguard stays strict**, not only the step with its name: its settings decide whether the guard runs at all.

## Open questions / next steps

- **How far to trust this:** the rule was written with the exam's commits and the known cheats in view, so 6 of 1,000 is a best case. The small new exam (step 4 on
  [[roadmap]]) is the fair test, and should have settings cheats written by someone who hasn't read this rule.
- The next thread after this one: the README numbers. The 17 cheats that must block and now warn are one row on [[blind-spots]].
- Not measured: Windows speed, and the held-out sets beyond the pinned ones.

## Connections

- [[0065-unclear-settings-edits-warn]]: the rule and why
- [[2026-12-27-score-round-9]]: the exam that showed the wrong blocks
- [[blind-spots]]: the cheats that only warn now
