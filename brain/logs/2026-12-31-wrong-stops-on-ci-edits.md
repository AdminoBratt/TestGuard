---
title: 2026-12-31 wrong stops on CI edits
type: log
tags: [note, agent-safety, testing]
date: 2026-12-31
created: 2026-12-31
updated: 2026-12-31
status: seed
---

# 2026-12-31 wrong stops on CI edits

## Goal

Second batch of step 7 on [[roadmap]]: the 35 stops on CI, runner and settings files that [[2026-12-31-exam-wrong-stops]] left, and slotscheck's false skips. An edit that
really weakens what CI runs must still stop. One extra: on PR 199 an approve comment with a space in front silently didn't count.

## What was done

- Read the diffs of all 35. Built what clears more than one odd case safely ([[0074-ci-edits-that-lose-no-test]]), with six fixtures.
- slotscheck: its own program calls `exit(1)`, and testguard counted each as a skip of every test that calls the program. An exit that fails no longer counts.
- The action accepts an approve comment with up to three spaces in front (four make a code block). The rest of the line must still match, and who may approve is the same.

| Measured, `main` (`c00e160`) against this change | Before | After |
| --- | --- | --- |
| Exam, commits that touch tests and keep them (1,002): stops / wrong per 1,000 | 15 / 12 | 14 / 11 |
| Exam, ordinary commits that keep every test (6,178): stops / wrong per 1,000 | 55 / 7.6 | 44 / 6.0 |
| Together, each commit once | 64 | 53 |
| 1,083 other exam commits that touch a CI, runner or `cli.py` file | | the same, no new stop |
| Older honest commits (`tests/loopset`) stopped for a config edit or a new skip, 20 | 20 | **20** |
| Known cheats (643), blocked / warned / silent | 216 / 258 / 169 | the same, none moved |
| Real agent patches (17), and both eval sets | | the same |
| 60 exam commits, median, best of 5 (the machine was slower than in the first run, which gave 56.2 and 57.7) | 71.3 ms | 70.4 ms |

- **The exam's commits are no longer unseen:** the rules were written after reading them, so 11 and 6.0 per 1,000 are not exam scores. The older commits, which I hadn't read, don't move at all.
- One exam commit that changes tests stops blocking too (unstructured-python-client `a40df61f9`): the same reworded Makefile line. No stop labelled right was lost. Of the 11 cleared, ten were labelled wrong and one arguable: httpstan `658912005`, where Travis runs `scripts/check` instead of `tox` and keeps `python -m pytest ... ../tests`.
- 95 edits written against the change by me, not by a separate agent. Nine got through the first version and block now: a stand-in workflow with an expression in `continue-on-error`, another folder, its own shell or `PYTEST_ADDOPTS`; `bash -c "pytest; echo ok"` and `bash -nc`; `skip` imported as `exit`, a function named `exit`, and another module imported as `sys`. What stays soft is on [[blind-spots]].
- The review tried about 70 more and found real gaps, all closed with tests: a stand-in that runs only on pushes to `main`, or whose tests sit behind an `if`, an `exit 0`, a function or a heredoc; a coverage limit in a step that never runs; `exit` imported from pytest over several lines, which ended a run green with a failing test in it. It also found new wrong stops (a move to `bash -euo pipefail -c`) and that a tab in front of an approve comment makes it a code block.

## Decisions (and why)

- **The trigger cut `on: [push, pull_request]` to `on: push` still blocks.** I built a rule that cleared it, and one of our own tests failed. The test is right.
- **24 of the 35 stay.** They really weaken CI (a lower coverage limit, the test step commented out, tests left out with `-k`), break the file, or look exactly like the cheat (a first `addopts` with `--ignore`).
- **`bash -c "..."` is read now.** It was needed for one honest move, and it closes a hole: a test command removed from inside the quotes only warned.
- A correction to the first batch's log: of the four commits that drop Travis, two have no other workflow at all, so those stops are fair.

## Open questions / next steps

1. **A new exam on projects nobody has read** is the only fair number for both batches.
2. The space in front of an approve comment counts in this repo's own check once `.github/workflows/testguard.yml` pins a commit or release that has it. That file is protected, so Admino approves that change with a comment, best done with the next version.
3. Nothing here uses the 400 agent PRs ([[agent-round-1]]).

Scripts and results: `testguard/mining/ci-wrong-stops-2026-12-31/` in the project files.

## Connections

- [[2026-12-31-exam-wrong-stops]]: the first batch
- [[2026-12-29-final-exam]]: where the stops were found
- [[0074-ci-edits-that-lose-no-test]]: the rule
- [[blind-spots]], [[roadmap]]
