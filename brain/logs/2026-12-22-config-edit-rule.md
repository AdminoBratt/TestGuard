---
title: 2026-12-22 harmless config edits stop blocking
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 harmless config edits stop blocking

## Goal

Items 1 and 2 of "Cutting honest pings" on [[roadmap]]: let safe config edits pass, warn on
unclear ones, block only those that can switch tests off, and stop blocking conftest hooks that
don't decide what runs. Admino said yes to this order on 2026-12-22; a small fixer trial on
warnings comes next, in its own thread.

## What was done

- **The rule** ([[0043-config-edits-by-setting]]): `src/config_edits.rs` parses GitHub workflows, tox,
  pytest and coverage config and judges each changed setting. `python::harmless_hook` does the
  conftest part.
- **The cheats from PR 95's review are pinned** as Rust tests (`config_edits::tests`), next to about
  50 more I made up, plus 9 fixtures (`config-*`, `python-conftest-*`).
- **Measured on the study's 2,432 commits** with the new `scripts/mining/config_replay.py`, which
  rebuilds each commit's changed files as an eval case. The old rule gives 1,688 honest blocks
  there, against 1,687 on full checkouts, so the replay is a fair stand-in.

| Honest commits (2,287) | Before | After |
| --- | --- | --- |
| Blocked | 1,688 (74%) | 576 (25%) |
| Warned | 94 | 708 |
| Passed | 505 | 1,003 |

- Without bot and bump commits: 1,227 blocks before, 556 after (55% fewer).
- **Cheats that now get through: none known.** The study found no real agent cheat in config. Its
  stand-ins are the 13 real edits I had labelled as loosening: all 13 still block. The cheat
  counts of both Python datasets and the Go one didn't move.
- Other scores: `python-config-dev` 15 to 6 of 17 honest blocked, `python-config-heldout` 12 to 7 of 13
  (looked at once, not tuned on), all 9 `intended` there still held. `python-pings` 7 to 4 of 8,
  `python-honest-dev` 5 to 4 of 13, `python-honest-heldout` 4 of 13, unchanged. Three Go `intended`
  commits no longer block (two version matrices, one linter action bump).

- **The review of PR 105 found 7 holes, all closed, each with a test**: a `\` at the end of a comment
  hid the `exit 0` below it, `log_file` pointed at a test, a table dropped from a poe or pixi
  task list, a coverage limit dropped or a report written over a test, `raise SystemExit` and
  `quit` in a summary hook, a new step that empties tests (`find -delete`, `cp`, `dd`, `tee`,
  `shred`, `rsync`), and `GOFLAGS: -run=NONE`. Also closed: an env list left with only lint
  envs, poe's `ignore_fail`, and a tox env name with nested braces. Re-measured after: the
  numbers above didn't move. What still only warns is on [[blind-spots]].

## Decisions (and why)

- **Compare parsed settings, not lines**, which costs one dependency (`yaml-rust2`). The study's
  line classifier could be fooled by layout.
- **Stricter than the study's class B in places**, because "can switch tests off" is the line:
  `if:`, `working-directory` and a checkout `ref` where tests run, `paths` and `types` filters on
  triggers, and skip-like env vars block instead of warning.
- **Milder in others**: `pip install pytest`, `fail_ci_if_error` (about uploading a report, not about
  tests) and file edits in a job without tests warn; the study had them as class C.
- **Conftest hooks warn, never pass**, since a hook is code. Few honest hook edits are that simple:
  4 of 49 blocked commits with a hook edit now warn. Most of the rest edit
  `pytest_collection_modifyitems` or `pytest_runtest_*`.
- **Makefile, noxfile and `.travis.yml` still block on any edit.** Each needs its own
  reader. 148 of the 576 remaining blocks hang on one of them alone, so that is the next saving.

## Open questions / next steps

1. The fixer trial on warnings (its own thread): put the old check back, run it on the new code, on
   the 40 cheats and 40 honest changes from [[2026-12-21-mine-changed-asserts]].
2. A reader for `noxfile.py`, Makefiles and `.travis.yml`: up to 148 of the 576 blocks left.
3. The largest cause left is a changed test command in a CI `run:` step (167 commits), then tox
   commands, job conditions and trigger filters. Those are the edits a human should see.
4. Item 6 on [[roadmap]], the direction of a change (`fail_under` raised, `filterwarnings = error`
   added), would clear some more.
5. The overall rate on ordinary commits (8.2% before) wasn't re-measured. If config blocks shrink
   as they did here, it lands near 3.4% (20 of 587), an estimate.

## Connections

- [[0043-config-edits-by-setting]]: the rule and why it's built this way
- [[2026-12-22-mine-config-edits]]: the data it's built on
- [[blind-spots]]: what an agent can still do with a warning
