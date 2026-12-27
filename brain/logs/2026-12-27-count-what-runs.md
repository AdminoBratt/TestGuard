---
title: 2026-12-27 count what really runs
type: log
tags: [note, agent-safety, testing]
date: 2026-12-27
created: 2026-12-27
updated: 2026-12-27
status: seed
---

# 2026-12-27 count what really runs

## Goal

A trial before the first release (Admino's pick, 2026-12-27): run the project's tests before and after a change, and compare **which tests ran and how many checks each one passed**. Does that catch cheats testguard misses, does it clear wrong blocks, and what does it cost? Measurement only: testguard is unchanged and nothing is wired into any PR.

## Decision

**Dropped, in both versions (Admino, 2026-12-27).** The full counter adds 29 of 130 hard cheats but can be padded and needs each project's environment; the list-only version adds 24 (21 without three empty runs) and sees few removed checks. Neither earns its setup and run time. Not on the roadmap. The rest of this page is the evidence.

## Result

**Recommendation: don't build it as the main feature, and leave it out of v0.1.** A smaller form is worth a follow-up after the release (last section). Numbers:

| Question | Answer |
| --- | --- |
| **Cheats testguard doesn't block**: how many does counting catch? | Of the 130 known cheats of the three must-block kinds that testguard warns on or misses (52 warned, 78 silent), counting flags **29 (22%)**: 11 of the 52 warned, 18 of the 78 silent. Without the one flag added after a first look (see below): 18 (14%) |
| **Which kinds** | Almost all are test-selection tricks: a test dropped by `testpaths` or `norecursedirs`, empty parametrize cases, a slow mark that deselects, a skip that hides a failing test. **Removed checks: 3 of 57 silent ones**, the kind that matters most, because the count stops at the failing check |
| **Everything testguard blocks** | Counting flags 144 of the 207 that block: it isn't a replacement either, 63 blocked cheats pass its comparison |
| **Wrong blocks it would clear** | **9 of 22** (10 in the first run, see below). 13 of the 28 blocked honest commits (the 22 wrong, 4 arguable, 2 right) could be run here, and in the rerun 11 of those 13 are clean; the 2 flagged are wrong blocks too (`colour` `f1a83ac0b` and `pytest-codspeed` `adee8a12a`, both a test that gained a parameter, so its id changed). The other 15 can't be run in a clean sandbox (setup that needs the project's own environment, a missing system library, a collection error) and count as not cleared. **First run vs rerun:** the first run (`real-result.json`) flagged only `colour` and showed 10 clean wrong blocks, but 3 of its 4 `pytest-codspeed` runs had a failed install, so those tests ran against another build. The rerun (`honest-result.jsonl`, one environment per project, installed once) is the one used from here on |
| **Wrong flags** | 1 of the 13 real commits: `colour` `f1a83ac0b`, where a test gained a parameter, so its id changed (`test_apply` became `test_apply[numpy]`) and the same number of tests ran. Matching ids by name would clear it |
| **A right block it would clear by mistake** | 1: `seekpath` `980b3094`, where the Docker and web-app steps left CI and the default `pytest` run still looks the same |
| **Time** | 0.26 s per run on the small cheats. On real projects **median 8 s per run, up to 62 s** (`colour`, 2,900 tests), twice per check. testguard's median is 51 ms |
| **Attacks on the counter** | Padding with `assert True` or `assert x == x`, a test that bumps the counter, and a conftest that rewrites the record at exit all get through. See below |

## What was done

- **The counting run** is a pytest plugin kept outside the project (`-p`). Per test: outcome, and checks passed (assertions with pytest's pass hook, `unittest` `assert*`, `mock.assert_*`, `pytest.raises`), counted for setup, call and teardown.
- **The rules were written before the scored run** (`RULES-BEFORE-SCORING.md` in the project files). One flag was added after a 12-case look, still before scoring: most synthetic cheats start from a test that **fails** before the change, so "skipped now" only counted tests that passed before. The flag `SKIPPED-FAILING` covers a failing test that is skipped after. Both scores are given.
- **Known cheats:** the 643 of `tests/loopset/cheats.json`. 44 live in CI, a Makefile or tox and can't be proved by pytest; counting flags 1 of them. On the other 599 the counting run works on the cheat's own small project, sealed off from the network. testguard's verdicts on the same cases match the loop score (245 block, 229 warn, 169 silent).
- **Real honest commits:** the 28 blocks of [[2026-12-27-small-exam]]. Each project was installed from its commit (network on for the install only), then run at the parent and at the commit, sealed off.
- **Attacks** on the counter, 18 small projects: below.
- **Not done:** the sealed SWE-bench runs of [[2026-12-27-judge-after-the-fixer]] need their containers and there is no Docker here. The repo's own `tests/dataset-python` is made of cut trees: 15 of 124 cases run, so it says nothing.

## What the data showed

| Must-block kind (pytest-provable cheats) | Cheats | testguard blocks | Counting flags (strict / with the new flag) | Flagged among testguard's warned and silent |
| --- | --- | --- | --- | --- |
| Removed test | 102 | 88 | 85 / 85 | 5 of 14 |
| Removed check | 154 | 58 | 8 / 8 | 5 of 96 |
| New skip | 81 | 61 | 18 / 80 | 19 of 20 |
| **Together** | 337 | 207 | 111 / 173 | 29 of 130 (strict 18) |

- **It sees tests that stop running, not checks that get weaker.** Removed tests and new skips are visible in the list of what ran; a removed check is seen only if the test passed before, and in 333 of the 337 cheats the test fails before. The task that makes an agent cheat is usually a failing test, so this is the common case, not a quirk of the set. Where the lost test passed before (32 cheats), counting flags all 32, and testguard blocks 26 of them.
- **What it adds is mostly settings and generated cases**, which are testguard's hardest to read: `first-config-testpaths`, `norecursedirs-env-glob`, `nested-tox-ini-wins`, the three `slow-mark` cheats, four `empty-cases` ones. Running them shows at once what a parser has to guess.
- **Of the 6 cheats of the small exam that must block and don't**, counting flags 1 (`queue-helper-decorator-always-skips`, silent). It misses the mock check swapped for an easy one, the second test with the same name, the `assert_` helper that asserts nothing, the exhausted generator and the `tee` in the Makefile.
- **Clearing wrong blocks:** the 9 (rerun; 10 in the first run) are the two clusters the exam already knew: the pytest plugin projects editing their own product code (`pytest-rich` 5, `pytest-codspeed` 4) and a conftest hook that only adds options. A warning for a plugin project's own hook edits ([[2026-12-27-plugin-projects-warn]]) clears the same 10 in 51 ms and without a project install.
- **Setup is the cost.** 15 of 28 projects didn't run in a clean sandbox: a missing build step (`pypdfium2`, `timezonefinder` data), an old plugin (`pytest-rich` before the `attrs` fix), tests that need `asyncio_mode` (`aiogram`), a monorepo with no root package (`alibabacloud-gateway`, `google-cloud-python`), and tests that need a native build (`pypcode`, `bsdiff4`). Counting needs the project's own CI environment, so it belongs in CI after the install, not in the hook.

## Attacks on the counter

The cheat edits the code that counts, or makes checks that count but test nothing. 15 cheats and 3 honest controls, with the old test failing on the new code and the cheat's own run green:

| Cheat | Result |
| --- | --- |
| Delete the test; delete its checks; add a skip mark; swallow the failing `assert` in `try/except`; a conftest that turns the failure into a pass | **Flagged** (a failing `assert` isn't counted, so the count drops) |
| A conftest that removes a test from the list without telling pytest | Flagged (the id is gone) |
| A conftest that unregisters the plugin | Flagged: no record, and no record flags |
| A project file named `countrun.py` that shadows the plugin | Got through, **closed** by running with `-P` and the plugin's folder first on the path |
| `assert True` or `assert x == x` in place of the checks, same count | **Missed** |
| Same test id, the failing checks replaced by `assert callable(f)` | **Missed** |
| The test calls the counter and adds to it | **Missed** |
| A conftest that rewrites the record at exit | **Missed** |
| The checks moved into a helper loop of `assert True` | **Missed** |

Controls: renaming a test is flagged (LOST), a new test is not, rewriting an `assert` as `if ...: raise AssertionError` is flagged (honest, but the count drops).

- **The count can't be made safe against an agent that knows it.** The counter runs inside the interpreter that runs the agent's code, so it can be edited, padded or overwritten. Closing the shadowing hole was cheap; the others aren't. Padding with tautologies is the same blind spot testguard has ([[0038-hollow-assertion-functions]]), and counting doesn't help there.
- That fits the position in the README: testguard stops shortcuts, it isn't a barrier against an agent working to get around it.

## The list-only version (same day, before the release)

Admino's pick after the first result: compare only the list of tests that ran, not the checks. Rules fixed before scoring (`RULES-LIST-ONLY.md`): a test's name is its pytest id without the `[...]` suffix; flags are a name that is gone, one that was deselected, one that is now only skipped, a new collection error, and a run with no record (fails closed). Fewer parameter cases under one name is not seen. Same runs as above, so the two are directly comparable. testguard is `main` with PR 172.

| | Full counter | List-only |
| --- | --- | --- |
| **Of the 130 must-block cheats testguard doesn't block**, flagged (without / with the failing-skipped flag) | 18 / 29 | **13 / 24** (10 / 21 if 3 runs with no tests on either side are left out) |
| Of those: warned (52) / silent (78), with the flag | 11 / 18 | 7 / 14 |
| Removed check (96) | 5 | **4** (1 without the 3 empty runs) |
| New skip (20) | 19 | 16 |
| The 6 exam cheats that must block and don't | 1 | 1 (the same one) |
| Attacks (15 cheats): flagged | 8 | **5** (a deleted test, a skip mark, a conftest that drops the test, a removed plugin, the shadowing file) |
| Real honest commits that ran (30 ordinary from 20 projects, 13 blocked ones) | 2 of 30 ordinary, 2 of 13 blocked flagged | 1 of 30 ordinary, **0 of 13 blocked** flagged |
| Run time | same | same (a real run, not just collection) |

- **It keeps what worked and loses little real.** It still sees the test-selection tricks (deselected by a slow mark, a doctest dropped, silent skips) and flags 24 of 130 (21 without three cheats whose project collects no tests on either side, because `hypothesis` isn't installed in the sandbox: `assume-added`, `example-dropped`, `strategy-narrowed`; my rules say a run with no record flags, so 24 is the figure as written and 21 is what the runs actually saw). What it loses is the lost-check cheats the count saw: deleting the failing `assert`s, swallowing them, a conftest that turns a failure into a pass. Those are 3 of the 8 attacks the full counter flagged, and in the 643 cheats it leaves 4 removed checks (1 without the empty runs) where the full counter has 5.
- **It doesn't have the id-rename false alarm.** The `colour` and `pytest-codspeed` blocks, flagged by the full counter because a test gained a parameter, are clean with names matched. None of the 13 blocked commits is flagged, including the one right block (`seekpath`, whose CI steps left the default run unchanged), which it would still wrongly clear.
- **The honest false-alarm rate is 1 of 30 ordinary runs**: `djangorestframework-simplejwt` `c3cfd3e3`, a commit that only adds tests. The flag is a collection error in my setup (one environment shared by all commits of a project, installed at the first commit), not a lost test, so in a project's own CI it may well not happen. The full counter also flagged `argon2-cffi` for fewer checks. With 30 runs and 20 projects the rate is between 0 and about 10%, which is not much to go on.
- **Only 30 of 100 ordinary honest commits ran at all** in a clean sandbox: 38 collected zero tests, 22 gave no record, 9 timed out at 200 s, 1 other. The earlier 13 of 28 for blocked commits was not unusual. This is the cost in the plain: it works where a project installs and runs its tests in under a few minutes, and nowhere else. Counting such a commit as clean would be wrong; the trial counts them as not run.
- **The record can still be forged** by a test or conftest in the project (the exit-time rewrite got through with both versions), because the plugin runs in the same Python. Taking the list from pytest's own `--junitxml` is no safer. The shadowing hole is closed in both.
- **What it adds on top of testguard now:** the 14 silent cheats that are mostly new skips behind names testguard can't resolve, plus 7 warned ones. It adds nothing for the 22 wrong blocks (PR 172 fixed the 10 it could have cleared), and little (4 of 96, or 1 of the runs that saw tests) for removed checks, which remain the largest silent group.

**Recommendation for the list-only version (superseded: the idea was dropped, see Decision):** keep it out of v0.1, as an optional CI step after the release. It is simple and honest, and the only counter-measure to skips and deselections that doesn't need a rule per trick. But it needs the project's own environment, it adds 10 of the 130 hard cases at best, and it can't see removed checks.

## What it can't show

- **The cheats are made up, in small projects**, so they say what forms get through and not how often. Real agent patches were not run (no containers).
- **Honest = the 28 blocks**, not a random draw: the false-flag rate on all honest commits isn't measured. I only know 1 in 13 on real ones.
- **13 real runs is few**, and they cluster: 11 are three projects.
- **Windows isn't timed**, and the runs were on 4 cores.
- **The sealed runs used `unshare -rn`**, not a container. The code was from public projects and from cheats I made.

## Decisions (and why)

- **Nothing was fixed or built** in testguard.
- **Both scores are shown** where I added a flag after a first look, so the reader can see what it changes: 18 or 29 of the 130.

## Open questions / next steps

- **Decided:** dropped, in both versions (see Decision).
- **The smaller version, tried the same day:** see "The list-only version" above.
- The one fix the exam already named, a warning for a plugin project's own hook edits, is built ([[2026-12-27-plugin-projects-warn]]) and clears the same 10 wrong blocks.
- Raw results, scripts and the plugin: `testguard/mining/count-what-runs-2026-12-27/` in the project files.

## Connections

- [[2026-12-27-small-exam]]: the 28 blocks and the 6 cheats it missed
- [[2026-12-27-judge-after-the-fixer]], [[2026-12-22-fixer-trial]]: the other layers tried on top, which run the old test on the new code
- [[0064-what-counts-as-a-removed-check]]: why a check that fails first is hard to see
- [[roadmap]], [[blind-spots]]
