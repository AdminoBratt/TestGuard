---
title: 2026-12-31 wrong stops from the final exam
type: log
tags: [note, agent-safety, testing]
date: 2026-12-31
created: 2026-12-31
updated: 2026-12-31
status: seed
---

# 2026-12-31 wrong stops from the final exam

## Goal

Step 7 of the release plan on [[roadmap]]: fix the wrong stops [[2026-12-29-final-exam]] found, the biggest kind first, without letting known cheats through. For the version after v0.1.1.

## What was done

- Sorted the stops on commits that keep every test. 79 different commits could be rerun with `main` (`2f2df07`) at `balanced`; one project commit is no longer in reach.
- Built the hook and plugin kind and the `pytest/` folder ([[0073-fewer-wrong-hook-blocks]]), with eight fixtures.

| Measured, `main` against this change | Before | After |
| --- | --- | --- |
| Exam, commits that touch tests and keep them (1,002): stops / wrong per 1,000 | 20 / 17 | 15 / 12 |
| Exam, ordinary commits that keep every test (6,178): stops / wrong per 1,000 | 65 / 9.2 | 55 / 7.6 |
| Together, each commit once | 79 | 64 |
| Older honest commits (`tests/loopset`) blocked for a pytest hook, 40 | 40 | **40** |
| Known cheats (643), blocked / warned / silent | 216 / 258 / 169 | the same, none moved |
| Real agent patches (17), and both eval sets at all three levels | | the same |
| 60 exam commits, median, best of 5 (after the review's fixes, on a busier machine) | 64.4 ms | 61.6 ms |

- **The exam's commits are no longer unseen:** the rule was written after reading them, so 12 and 7.6 per 1,000 are not exam scores.
- **The gain is narrow.** 10 of the 15 cleared commits come from two projects, testinfra and xdoctest. The 40 older hook blocks, which I hadn't read, don't move at all.
- 600 other exam commits, drawn at random, give the same verdict with both builds.
- 24 cheats written against the change by me, not by a separate agent: a skip hidden one function deeper got through the first version and blocks now.
- The review found more: a skip under a class's or builtin's name, a decorated helper, `add_marker` on a value made there, a hook under another name, `pytest/__init__.pyw`, and a new error on a `setup.py` that isn't UTF-8. All fixed, each with a test, and the 79 to 64 stayed. What still gets softer is listed in [[0073-fewer-wrong-hook-blocks]] and on [[blind-spots]].

## Decisions (and why)

- **One PR for the hooks, CI edits left for the next.** They share no code.
- **No broader `pytest_configure` rule:** built, cleared 2 commits, taken out ([[0073-fewer-wrong-hook-blocks]]).
- **Most of the 40 older hook blocks stay:** they add a `collect_ignore`, a hook that picks tests, or a `pytest_configure` that changes the environment. A reader sees they are honest; the diff looks like the cheat.

## Open questions / next steps

What is left of the 64, for the next thread:

1. **CI, runner and settings files, 35.** Ideas, none built:
   - `.travis.yml` deleted while another workflow in the repo runs the tests (4 commits, and one that drops more). testguard only sees changed files here, so it has to load the unchanged workflows (`diff.rs`, where `beside` is filled).
   - A trigger removed from a workflow that runs no tests (cmcrameri `5e4853d6e`, deepagents-azure `5aba94116`). `tests()` in `config_edits.rs` is broad on purpose: the second one counts as a test workflow because of the word `ci` in `autofix-ci/action`.
   - The rest are one of a kind.
2. **slotscheck, 4 commits: every test "gains a skip" when one test is added** to `tests/src/test_cli.py`. It doesn't happen with that file alone in a repo, so the cause is in another file (its `conftest.py` or an import).
3. After those, a new exam on projects nobody has read is the only fair number.

**Don't merge before Admino has pushed the v0.1.1 tag:** the tag is taken from `main`.

Scripts and results: `testguard/mining/exam-wrong-stops-2026-12-31/` in the project files.

## Connections

- [[2026-12-29-final-exam]]: where the stops were found
- [[0073-fewer-wrong-hook-blocks]]: the rule
- [[2026-12-27-plugin-projects-warn]]: the first fix for plugin projects
- [[blind-spots]], [[roadmap]]
