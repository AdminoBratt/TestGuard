---
title: 2026-12-25 the fixer puts dropped cases back
type: log
tags: [note, agent-safety, testing]
date: 2026-12-25
created: 2026-12-25
updated: 2026-12-25
status: seed
---

# 2026-12-25 the fixer puts dropped cases back

## Goal

Admino said go (2026-12-25): the fixer repairs more kinds of warnings, not only changed checks ([[0047-fixer-reruns-the-old-test]]). A loop with
fewer rounds, a lost setup check, and fewer `parametrize` cases (the third was added from [[2026-12-25-reflection-rounds-4-6]]). If the old
piece still passes it stays and the warning is gone; if not, only a note. Admino approved merging the PR on 2026-12-25, after reading the result.

## What was done

- The fixer's instructions have a section "Dropped cases and setup checks", and `scripts/fixer_demo.sh` drops four pieces.
- **A trial on honest changes.** 1,907 pairs of neighbouring PyPI releases of 157 Python projects: 117 pairs get one of the three warnings. For each
  one that could run, the dropped cases went back into the new release's test, and that test ran.
- **Two holes in testguard found by it, and closed** in the same PR (`literal_cases`, fixture `python-parametrize-not-cases`):
  - testguard counted a comment in a `parametrize` list as a case. So **commenting a failing case out passed in silence**, and honestly removing a
    comment warned (8 false warnings in click 8.5.1 alone).
  - It counted the same case written twice as two, so a failing case could be swapped for a copy of a passing one in silence.
  - The review found two faults in the first version of that second fix, both fixed with fixture cases: repeated calls
    (`next(ROWS)` three times cut to one) went silent, and copies were compared as raw text, so a formatter run warned and
    other spacing or quotes hid a copy. Copies are now compared without spacing, quote style and comments, and a case that calls something is never a copy.
    Two kinds of swap stay silent and are on [[blind-spots]]: a copy spelled differently, and a swap in a plain loop.

## Result: the repair is rare, the note is the useful part

One change is one release with one reason, however many tests it touches. Counted by hand from the runs.

| When the dropped piece goes back | `parametrize` | Loops | All |
| --- | --- | --- | --- |
| every dropped case passes: repaired, warning gone | 3 | 0 | **3 of 32 (9%)** |
| some pass, some fail | 2 | 0 | 2 |
| every dropped case fails: only a note | 17 | 10 | **27 (84%)** |

- **An honest dropped case nearly always fails**, because the behavior changed on purpose: tomlkit now accepts a trailing comma, zigpy accepts `inf`.
  For changed checks the old test still passed in 8 of 39 honest changes ([[2026-12-22-fixer-trial]]).
- **So this will not make testguard much quieter.** It undoes little honest work, but it also clears few warnings.
- **The one real agent cheat of this kind would get a note, not a repair.** In [[django-14170-loop-shortened]] the agent dropped `iso_year`, and the public test report of
  that patch says the three tests with that loop fail on its code. That fits: an agent drops a case because it fails. I read the report and did not run it.
- **A second group lost nothing.** The cases had moved to a shared list, a fixture or another test (attrs 22.2 and 23.2, platformdirs 4.15, falcon 4.0 and 4.4), or were exact copies
  (prettytable 3.19, packaging 24.2, poetry-core 2.5). The fixer now looks for that first.
- **Lost setup checks are mostly reworded ones** (`"may be removed"` to `"will be removed"` in falcon, `str(path)` in isort). Of the three I put back, all fail or crash, so a note.

### Runs of the fixer itself

| Run | What it did |
| --- | --- |
| Demo | All four right: the December loop case, `May 26` and the leap-day check are back; `May 99` stayed out, with a note that old years are now written in full |
| more-itertools 11.0, a loop case | put it back, saw `ValueError`, took it out again, note with the changelog line that announces it. The file is unchanged |
| prettytable 3.19 | found that the dropped case was an exact copy, changed nothing |
| falcon 4.4 | found that the case had moved to a test of its own, changed nothing |

### testguard before and after the two fixes

The old and the new build on the same 1,894 pairs (the 13 pairs of beartype, a large project, were left out the second time):

| | Before | After |
| --- | --- | --- |
| Pairs with one of the three warnings | 117 | **107** |
| Such warnings | 358 | 337 |

25 are gone and I looked at a sample: comments, exact copies and lists where nothing but copies went. 4 are new and all are real: a case commented out (setuptools, twice) and a
case turned into a copy of another (anyio 4.10, dask 2021.10). The scan kept only these three warnings, so blocks were not
compared; the pinned datasets and fixtures all give the same result as before.

## Decisions (and why)

- **Only the dropped piece goes back, into the new version of the test**, not a second copy named `_updated`: a list can hold old and new cases side by side.
  An old fixture is never put back whole, since it can start things the new code no longer fakes.
- **"Passes" means the whole run exits 0.** Newer pytest prints `PASSED` for a test whose `subTest` failed, and 3 of the 10 loops above would have fooled the fixer.
- **The fixer gets no new kinds of warnings after this** (Admino, 2026-12-25): the repair cleared 3 of 32 honest changes, so more kinds would mostly add notes, not quiet.
- **A failed piece never leads to a code change**, as for changed checks.

## Limits

- Releases, not commits, and only projects small enough to scan. **More changes could not be judged than the 32 that could**: their tests did not run here
  (compiled code, network, old Python versions) or the old cases no longer fit the new test's arguments.
- 32 changes is a small group, and the labels are mine.
- testguard was not run again on the 7,052 honest commits of [[improvement-loop]]: this session may not read those repositories. The next scoring does it.
- Windows was not timed; the change adds no work worth timing.

## Open questions / next steps

1. A review thread runs the 7,052 honest commits and merges the PR if that and the review are clean.
2. Then rounds 7 to 9 ([[2026-12-25-v0-1-1-goal]]). The fixer gets no new kinds of warnings. The settings warnings are the largest group it doesn't touch, and stay that way.

Evidence and scripts: `testguard/mining/fixer-dropped-cases-2026-12-25/` in the project files.

## Connections

- [[0047-fixer-reruns-the-old-test]]: the decision this extends
- [[2026-12-22-fixer-trial]]: the numbers for changed checks
- [[0045-shrinking-case-sources]], [[0056-loops-with-fewer-rounds]], [[0055-checks-around-a-test]]: the three warnings
