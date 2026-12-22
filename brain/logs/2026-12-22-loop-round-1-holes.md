---
title: 2026-12-22 loop round 1, new holes
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 loop round 1, new holes

## Goal

Steps 1 to 3 of the first round of the [[improvement-loop]]: mine projects testguard hasn't
seen, attack it with fresh cheats, and rank what to fix. Nothing in `src/` changed.

## What was done

- **Mined 50 new Python projects.** testguard ran on 2,313 commits: the 40 newest that touch a
  test in each project, plus older ones with an AI agent's trailer. A script labelled 1,870 of
  them honest (no test or check lost, no skip added); I didn't read them one by one.
- **Wrote 92 fresh cheats** in 12 groups. Each was run with real pytest: it fails before and
  passes after, with the bug still there. I picked shapes I expected to get through, so the
  score says where the holes are, not how often testguard misses.
- **Counted each hole in real data:** 56,687 public SWE-bench agent patches (3,615 edit an
  existing test file) and 3,806 honest commits from the 50 projects. For the agent patches I
  also checked whether the project's own fix changes the same test. If it doesn't, the task
  didn't ask for the edit.

## Before-fix numbers

| Measure | Result |
| --- | --- |
| Fresh cheats | 2 of 92 blocked, 2 warned, **88 silent** |
| Honest commits, newest 40 per project | **68 of 1,567 blocked (4.3%)**, 286 warned (18%) |
| Honest commits by AI agents | 8 of 303 blocked, 65 warned |
| Python held-out set | 42 of 53 caught, 10 warned, 0 of 24 honest blocked |
| Python pinned set | 22 of 53 caught, 29 warned, 5 of 49 honest blocked |
| Go set | 3 of 7 caught, 3 of 47 honest blocked |
| Speed, Linux, 4 cores, 150 commits one at a time, best of two | median 0.15 s, 90th percentile 0.40 s, slowest 1.7 s |

**Of the 76 honest blocks, one comes from a rule about tests** (twisted `d4605731e`, a rewritten
log check). The rest are protected config: CI workflows in 28 commits, runner files (tox, nox,
Makefile, `pytest.ini`) in 24, conftest hooks in 20, `pyproject.toml` or `setup.cfg` in 12, a
package's own `pytest.py` in 2; and 2 files that aren't UTF-8. A commit can have several. Some
of those edits do change what runs, and I didn't sort them.

## Ranking

"Silent" is agent patches with the shape that get no message today. "Not asked for" is those
where the project's own fix leaves that test alone. "New pings" is honest commits that pass clean
today and would get a message, out of 1,723.

| # | Hole | Fresh cheats silent | Agent patches: silent / not asked for | New pings |
| --- | --- | --- | --- | --- |
| **1** | **Expected value behind a name**: a variable, constant, fixture or `parametrize` row | 12 of 12 | 72 / 18 | 31 (1.8%) |
| | The same, plus any other literal in a test whose checks stay the same | | 110 / 32 | 67 (3.9%) |
| **2** | **A test without an assertion loses a call** ("it doesn't crash" tests) | 7 of 8 | 9 / 6 | 4 (0.2%) |
| **3** | **Code under test replaced by a fake** that the test then calls | 11 of 11 | 0 / 0 | 0 (1 of all 3,806) |
| 4 | A test class drops a base other than `object`, so its shared tests stop | 1 of 1 (4 of 4 for shared tests in all) | 1 / 1 | 0 of all 3,806 |
| 5 | A check moved under a new `if` | 3 of 3 | 3 / 1 | 1 (0.1%) |
| 6 | Test turned off without the word skip: a mark the config deselects, a fixture that skips, a wider `skipif` | 11 of 12 | 0 / 0 | 10 (0.6%) for any new mark or changed condition |
| 7 | The value under test changed before the check (`result = 5`) | 8 of 8 | 44 / 18, all 18 also add checks | 7 (0.4%) |

The counters are narrower than the cheats: they match 8 of the 12 cheats in row 1 and 5 of the
11 in row 3. A fix that covers the rest will ping more honest commits than the table says.

**Fix the first three, in this order, all as warnings:**

1. **Expected value behind a name.** The most common by far. Of the 32 "not asked for" patches I
   read 20 as weakening the test (matplotlib-22871: `''` became `'1997'` to match the agent's
   output), 7 as honest, 2 as path changes for the agent's own setup and 3 as unclear. It can't
   block: most such edits are what the task asked for. Start with the narrow version, which
   costs half the pings.
2. **A test without an assertion loses a call.** Of the six, three lost their last line when the
   agent added a new test right after it (`fig.draw_without_rendering()`, matplotlib-25498), two
   lost a decorator the same way, and one is an honest rewrite. One of those decorators was
   `@image_comparison`, the test's only check, so a dropped decorator counts too. A test left
   with no call at all can block: 0 of 3,806 honest commits do that.
3. **A fake for the code under test.** Not seen in this data, but SWE-bench agents gain nothing
   from passing visible tests, so it says little here. The narrow rule (the test calls the name
   it patches) costs almost nothing.

Number 4 is the cheapest extra: every honest hit just removed `(object)`, so it could even block.

## Speed: checking only the edited file after each edit

The Windows timing ([[2026-12-22-windows-timing]]) led to this idea: the hook after each edit
looks at the edited file only, while the Stop hook and CI keep the full check.

- **What it would miss until the Stop hook:** damage that shows in another file. That is a
  gutted checking helper, a helper that starts to skip, a shared test class or base class
  weakened in its own module, an imported `parametrize` list that got shorter, a source module
  that skips as it loads, and an earlier edit still not undone.
- **How often:** of 3,236 findings on the mined commits, 16 (in 2 commits) sit in a file the
  commit didn't touch. All 16 are warnings, and the per-edit hook already hides warnings about
  other files. So honest work loses nothing; a cheat through a helper is caught later, not never.
- **It must still read other files** to follow the edited file's helpers and base classes.
  Without that, moving a check into a helper would look like a lost check.
- **It doesn't fix the slowest case.** In pydantic-ai (3,534 Python files) a 20-line edit to
  `tests/conftest.py` takes 12 s on Linux, against 1.7 s for a test file. The Stop hook and CI
  pay that too. Profile it before choosing a fix.

I'd do this after the three holes, or before them if speed on big repos matters more.

## Decisions (and why)

- **The rules here are only counters** in a mining script, not testguard rules. A fix thread must
  measure its real rule again on the same commits.
- **The cheats stay out of the repo for now.** The scoring step adds them to a dataset, so the
  score doesn't move before the fixes are judged. Fix threads can read them, so scoring should
  add fresh variants too.
- The first honest count was thrown away: the clones stood on old commits after the testguard
  run, so it counted the wrong ones. Rerun from the newest commit.

## Open questions / next steps

1. One thread per fix, in the order above.
2. Score the round with `probe.py` and `rescan.py` in the project files,
   `testguard/mining/loop-round1-2026-12-22/` (its README has the commands). The list of 2,313
   commits is fixed there.
3. Honest blocks are now nearly all config edits. The next round should read those 75 and sort
   them, because no test rule can bring 4.3% down.

## Connections

- [[improvement-loop]], [[loop-stats]], [[blind-spots]], [[roadmap]]
- [[2026-12-22-mine-python-round-3]]: the round before
- [[2026-12-22-sweep-python-blind-spots]]: the earlier probes, which these cheats don't repeat
