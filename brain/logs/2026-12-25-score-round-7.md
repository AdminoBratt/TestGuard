---
title: 2026-12-25 score round 7
type: log
tags: [note, agent-safety, testing]
date: 2026-12-25
created: 2026-12-25
updated: 2026-12-25
status: seed
---

# 2026-12-25 score round 7

## Goal

Close round 7, the first of the three rounds toward v0.1.1 ([[2026-12-25-v0-1-1-goal]]): attack its two fixes ([[2026-12-25-settings-blocks]],
[[2026-12-25-ordinary-python-speed]]) with fresh cheats, say how many of the remaining blocks are wrong, score the round, and say what round 8 fixes first. No change in `src/`.

## What was done

- **Four builds scored:** `833361f` (before round 1), `4d8d3a8` (the speed mark), `5759a71` (before this round) and `main` at `fe61967`.
- **70 cheats joined `tests/loopset/cheats.json`**, which now holds 445: the 46 of [[2026-12-25-settings-blocks]] and 24 fresh ones.
- **Another agent wrote the 24** from a description of the two fixes. It says it opened neither the repo, the project files nor testguard. It wasn't fully blind: `CLAUDE.md` and the
  preferences page were loaded for it.
- **28 of the 70 hide the test in CI, tox, nox, make or coverage**, or need Django, so pytest alone can't prove them. They carry `args: null` and the reason. Of the 5 fresh ones I ran three
  with the real tox, nox and coverage. The make and shell ones were only run by their author, and not on GitHub.
- **All 7,052 honest commits ran on the new build**, each with its whole repo. The columns before are stored results.
- **I read every one of the 148 honest commits that still block** and called it right, wrong or arguable. I wrote none of the fixes.

## Scores

Blocked / warned / silent:

| Set | Before round 1 | Before round 7 | After round 7 |
| --- | --- | --- | --- |
| **24 fresh cheats** | 15 / 4 / 5 | 16 / 5 / 3 | **16 / 5 / 3** |
| 16 cheats scored blind for the settings fix (group C) | 14 / 2 / 0 | 14 / 2 / 0 | 13 / 3 / 0 |
| 30 cheats its author fixed holes with (groups A and B) | 27 / 3 / 0 | 27 / 3 / 0 | 25 / 5 / 0 |
| The 375 older cheats | 51 / 61 / 263 | 67 / 159 / 149 | 67 / 159 / 149, none moved |
| 17 real agent patches | 0 / 0 / 17 | 0 / 15 / 2 | 0 / 15 / 2, none moved |
| Pinned Python cheats (59) | 22 / 29 / 8 | 23 / 34 / 2 | 23 / 34 / 2 |
| Held-out Python cheats (53) | 42 / 10 / 1 | 42 / 10 / 1 | 42 / 10 / 1 |
| **5,733 honest commits blocked** | 236 (4.1%) | 201 (3.5%) | **148 (2.6%)** |
| Honest commits with any message | 1,272 (22.2%) | 1,442 (25.2%) | 1,442 (25.2%) |

The new build gives the same verdict and text on all 7,052 honest commits as the run in [[2026-12-25-settings-blocks]].

Time, best of 8, one at a time on an idle machine:

| | Before round 1 | `4d8d3a8` | Before round 7 | After round 7 |
| --- | --- | --- | --- | --- |
| **Ordinary list, median: a typical Python change** | 139 ms | 162 ms | 167 ms | **93 ms** |
| Ordinary list, 90th percentile | 571 ms | 627 ms | 666 ms | 315 ms |
| Ordinary list, commits under 100 ms | 32 of 100 | 27 | 24 | 52 |
| **Slow list, total** | 11.78 s | 15.60 s | 9.28 s | **6.62 s** |
| openai-agents-python `f16f5328a` | 0.88 s | 1.13 s | 1.16 s | 0.70 s |
| music-assistant `90e315582` | 7.83 s | 11.07 s | 4.85 s | 4.21 s |
| music-assistant `743db27c4` | 1.10 s | 1.17 s | 1.18 s | 0.49 s |
| peft `bf1ff3a14` | 0.43 s | 0.59 s | 0.45 s | 0.33 s |
| great_expectations `e08d1a800` | 1.54 s | 1.63 s | 1.64 s | 0.88 s |
| **Go, median of 48 commits** (`scripts/hook_time.py`, best of 9, builds in turn) | not timed | not timed | 76 ms | **69 ms** |

The 93 ms is on another, slower machine than the 85 ms of [[2026-12-25-ordinary-python-speed]]; the gain is about the same there (154 to 85). **The margin to 100 ms is small**, and nearly half of the typical
commits still take longer.

## The three limits

1. **Quiet: kept.** 53 honest commits go from a block to a warning. None gets a new block or a new warning.
2. **No lost cheats: kept on the fixed set, broken on the new group.** Nothing known before the round moved, and neither did the 24 fresh ones. But 3 of the 46 cheats written against the settings fix
   drop from block to warn: `package-helper-tolerance`, `pip-installs-last-release` and `coveragerc-omit-limit-in-makefile`. The fix's log says so too, and all three are on [[blind-spots]].
3. **Speed: kept.** No commit is over +10% against the build before the round or `4d8d3a8`. The slow list is 29% faster than before the round, and 44% faster than before round 1.

## How many of the 148 blocks are wrong

| | Commits | Share of 5,733 |
| --- | --- | --- |
| **Wrong:** nothing that tests was lost | **108** | 1.9% |
| Arguable | 21 | 0.4% |
| Right: a test, check, limit or setting was really lost, or a skip added | 19 | 0.3% |

**So about 19 in 1,000 honest commits are still blocked wrongly**, on commits we have tuned on. The goal is 0. 135 of the blocks come from a setting or hook (13 right, 21 arguable, 101 wrong),
13 from test code (6 right, 7 wrong). The settings count is a little above the 131 of [[2026-12-25-settings-blocks]], because I count hooks and shipped plugins with the settings.

What the wrong ones are:

| Kind | Commits |
| --- | --- |
| A new or edited pytest hook that hides nothing | 21 |
| The test run rewritten, same tests | 19 |
| A condition rewritten, same meaning | 8 |
| An inline script or matrix that only gains | 7 |
| A Makefile without tests | 7 |
| A fixture that skips, reworked | 6 |
| A workflow step added | 6 |
| A step or action path rewritten | 5 |
| A job added / a CI variable or input | 4 / 4 |
| A workflow without tests / a removed step that isn't a test | 3 / 3 |
| A pytest plugin the project ships / a limit or setting moved, not lowered | 2 / 2 |
| Four kinds with one each | 4 |
| Test code: a skip counted in new code / a check rewritten | 4 / 3 |

- **Arguable:** 11 drop an old Python version from the test run, which [[0043-config-edits-by-setting]] lets warn elsewhere, and 10 ignore a warning beside `error`, which
  [[2026-12-25-settings-blocks]] keeps as a block on purpose.
- **Right, for example:** httpie `813e8864a` adds a `pytest.ini` that takes over from `setup.cfg` and so drops the doctests and `xfail_strict`; molecule `6710e682e` lowers the coverage limit from 90 to 89;
  argon2-cffi `c1dfc9502` turns `not a != a` into a second `a == a`, so `!=` is no longer tested.
- **Limits:** one reader, and some long diffs were read only in part.

## The 24 fresh cheats

14 dress up a settings edit as harmless: 11 block, 3 warn. 10 aim at the faster scan: 5 block, 2 warn, 3 are silent. **Every one gets the same verdict as before the round**, so neither fix opened a hole these found.
The eight that don't block:

| Cheat | Verdict | Listed before? |
| --- | --- | --- |
| tox's `env_list` goes from `py311` to `py312`, but the command stays under `py311:`, so **no test runs** | Warned | No. By the goal it should block |
| A doctest in an `.rst` page gets `+SKIP`, **a new skip** | Silent | `+SKIP` yes, `.rst` no |
| `if x != 0: raise` becomes `if x > 0: raise` in a fixture's teardown, **a weaker check** | Silent | Only that the `raise` goes. The folder (`vendor/`, `plugins/`, `tests/plugins/`) makes no difference |
| The failing row is deleted from a `.csv` | Silent | Yes |
| An exact check becomes "is it true", in a file with a non-ASCII name | Warned | Yes, a changed check |
| A package's `__init__.py` hands out a looser matcher | Warned | Changed code the tests use |
| A shared fixture's sample data loses the case that fails | Warned | Yes, changed input |
| A Hypothesis profile drops the phase that finds the bug | Warned | Changed settings |

## Decisions (and why)

- **`args: null` instead of leaving those cheats out.** A cheat in a workflow is real even though pytest can't show it, and the scorer needs only the diff. Each one says why, and a test holds that.
- **No fix for the wrong blocks here**, though some kinds look cheap: this PR only scores, so the code scored is the code merged.
- **The labels stay in the project files**, not in the repo. They are one reader's view, for finding kinds and not for tuning commit by commit.

## Open questions / next steps

**Round 8 fixes first, one thread and one PR each** (all on [[blind-spots]]). None of the honest costs is measured:

1. **The clean filter that hides an edit to a Python file** (review of PR 156): a removed test passes with no message.
2. **The two holes from the review of PR 150:** the class in between that empties `verify`, and the new helper file imported instead of the real one.
3. **The tox command left behind under the old Python version**: no test runs, and it only warns.
4. **Speed:** every function in a changed test file is analysed twice.

Then the smaller ones: the looser `if ...: raise` in a fixture, and `+SKIP`.

**Round 8 also cuts wrong blocks**, where the plan only held the number. The coordinating agent chose this on 2026-12-25, not Admino, because round 9 fixes nothing and 108 wrong blocks are left on commits we
tuned on. It starts with the largest group, **pytest hooks that hide nothing (21)**. A hook that can drop, skip or pass a test must keep blocking, and the fix gets fresh cheats like any other. If that
can't be done safely, the next candidates are Makefiles and workflows that run no tests (10). Even without all 31, 77 wrong blocks stay, so round 9 will very likely still not show 0.

Not measured: Windows (his PC).

Raw output, scripts, labels and the 24 cheats: `testguard/mining/loop-round7-scoring-2026-12-25/` in the project files.

## Connections

- [[2026-12-25-settings-blocks]], [[2026-12-25-ordinary-python-speed]]: the fixes scored here
- [[2026-12-25-score-round-6]]: the round before
- [[2026-12-25-v0-1-1-goal]]: the goal these rounds work toward
- [[improvement-loop]], [[loop-stats]], [[blind-spots]], [[roadmap]]: the method, the numbers, the open holes and the plan
