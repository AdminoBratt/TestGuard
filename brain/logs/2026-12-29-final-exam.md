---
title: 2026-12-29 final exam before the release
type: log
tags: [note, agent-safety, testing]
date: 2026-12-29
created: 2026-12-29
updated: 2026-12-29
status: seed
---

# 2026-12-29 final exam before the release

## Goal

Score the build Admino will release, [PR 186](https://github.com/AdminoBratt/TestGuard/pull/186) at `5ca04f4` (the three levels of [[0070-few-deleted-tests-warn]]), on projects not used for tuning, the held-out set or the small exam ([[2026-12-27-small-exam]]), and answer four questions for each level. Fixes nothing, and leaves PR 186 and this PR unmerged until Admino has read the numbers.

## Where the goal stands

| Question | `strict` | `balanced` (default) | `quiet` |
| --- | --- | --- | --- |
| 1. Wrong blocks per 1,000 commits that keep every test and check: commits that touch tests (1,002) | 18 (range 8 to 32) | 17 (7 to 30) | 17 (7 to 30) |
| 1. The same, ordinary commits (6,178) | 9.4 (6.1 to 13.1) | 9.2 (6.0 to 13.0) | 9.2 (6.0 to 13.0) |
| 2. Commits stopped, of the 1,272 that touch tests | 207 (16.3%) | 107 (8.4%) | 80 (6.3%) |
| 2. Commits stopped, of 6,526 ordinary ones | 312 (4.8 in 100) | 170 (2.6) | 130 (2.0) |
| 3. Real agent cheats (123) blocked / warned / silent | 60 / 58 / 5 | 36 / 82 / 5 | 23 / 95 / 5 |
| 3. Invented cheats (649) blocked / warned / silent | 250 / 230 / 169 | 220 / 260 / 169 | 208 / 272 / 169 |
| 4. Median, 90th percentile, slowest (100 commits) | 64 ms, 213 ms, 1.5 s | 61 ms, 214 ms, 1.5 s | 61 ms, 216 ms, 1.5 s |

**The goal of no wrong blocks is not met at any level, and the level doesn't change that.** The wrong blocks are edits to `conftest.py`, pytest plugins' own modules, CI and runner files, which the levels never touch. What the levels change is how deleted tests and lost assertions are treated, and that is where stops fall: 8.4% instead of 16.3% of commits that touch tests at `balanced`, 2.6 instead of 4.8 in 100 ordinary commits.

## What was done

- **Build:** PR 186 at `5ca04f4`, `cargo build --release`, no change of any rule. The rules of the exam were written before any score ([[2026-12-27-small-exam]]'s method; file `RULES-BEFORE-SCORING.md` in the project files, with two amendments made while reading, both about how many blocks I read).
- **Levels without a code change:** per commit, git plumbing builds a base (the commit's parent plus a `testguard.toml` with `level = ...`) and an after (the commit plus the same file), and `testguard check` runs on that, as a user would set it. `eval --level` scored the two eval sets.
- **Projects:** the top 15,000 PyPI packages (list of 2026-12-01 from `hugovk/top-pypi-packages`), shuffled with seed `5ca04f4`; left out: every `owner/name` anywhere in the repo or the mining folder and the loop set's honest commits. 71 projects were used; 1,272 of their newest commits that touch a Python test file (1,002 of them `keeps` by the script, 270 `changes`), and 6,554 random non-merge commits of the same projects (28 without a parent were left out). The lists were checksummed before testguard ran (`frozen.sha`).
- **Cheats:** no new ones (Admino, no new ideas before the release). Real: the held-out set (53), the dev set's real cases (53), and the 17 real patches of `tests/loopset/real` (picked because an older build let them through). Invented: `tests/loopset/cheats.json` (643) and the dev set's 6 written ones. **The held-out set was looked at while the levels were chosen** (reported, not used to pick a limit); everything else was used for tuning.
- **Read:** every one of the 87 blocks on a commit that keeps all tests and checks (21 on the first set including one error, 66 on the ordinary set), and a seeded sample of the other blocks at `strict`: 60 of 186 and 100 of 312. I read the 24 and 43 of those that still block at `balanced`; the other 36 and 57 only warn there and were skimmed, not judged. One reader, one pass; no re-read.
- **Speed:** 100 of the 1,002 honest commits, plain git, one check at a time, best of 8, on the cloud container used for the exam (Intel Xeon 2.10 GHz, 4 cores, 15 GB, Linux). Whole project clones.
- **The "79% to 41% on the dev set" the reviewer quoted** is not on the blind-spots page. The pair comes from [[loop-stats]], round 0: 42 of 53 (79%) on the held-out set against 22 of 53 (41%) on the pinned dev set, both at a build before levels. At `strict` now: held-out 42 of 53 (79%), dev 23 of 59 (39%); at `balanced`: 24 of 53 (45%) and 16 of 59 (27%). So nothing needed correcting on the page; the README's numbers are the levels' own.

## Honest commits that keep every test and check

| Set | Commits | `strict` stops | wrong | arguable | right |
| --- | --- | --- | --- | --- | --- |
| Touch tests | 1,002 | 21 (20 blocks, 1 error) | 18 | 3 | 0 |
| Ordinary | 6,178 | 66 | 58 | 6 | 2 |

At `balanced` one of the first set's wrong blocks only warns (a test file rewritten from unittest to pytest functions, tehmaze/ansi), and the same commit in the ordinary set; `quiet` changes nothing more on honest commits, except that one ordinary arguable block (a lost assertion) only warns. What they are, from the 87:

| What the commit does | Blocks (all wrong unless said) |
| --- | --- |
| Edits a `conftest.py` fixture or hook, or a pytest plugin project's own module (a fixture's image name, an added option, an env reset) | 30 |
| Edits a CI workflow, Travis, tox or runner file with no effect on the tests (a version bump, Travis dropped for GitHub Actions, a test step added) | 31, plus 2 arguable |
| Test settings in `pyproject.toml`/`setup.cfg` (first pytest settings of a new suite, a coverage option, a file that deselects tests by default: that one is right) | 4, plus 1 arguable and 1 right |
| Tests moved, renamed or replaced when a project went from unittest to pytest or cut a feature | 4, plus 3 arguable |
| A test is said to gain a skip: a new test in the file, an early `return` after a `pytest.raises`; one `skipif` that never held becoming a plain `skip` was right | 6, plus 2 arguable and 1 right |
| A file testguard can't read: a workflow that isn't UTF-8 (the error), a `pyproject.toml` with broken TOML | 1 wrong, 1 arguable |

**They come in clusters:** the 87 blocks are 80 different commits (the two sets share 7) in 34 of the 71 projects, and testinfra, django-ipware, inline-snapshots and xdoctest alone have 32 of the 80. That is why the range is wide; the small exam's 22 in 1,012 and this exam's 18 in 1,002 are inside each other's ranges.

## Commits that lose something, sampled

Of the sampled stops that still block at `balanced`: on commits that touch tests (24 read of 60 sampled) 0 right, 9 arguable, 15 wrong; ordinary (43 of 100) 4 right, 12 arguable, 27 wrong. At `quiet`: 0 / 7 / 9 (16) and 4 / 5 / 21 (30). The 4 right ones are a test disabled "for now", a skip added with a stated reason (two, SQLAlchemy dialect suites) and 16 tests skipped on a platform. Wrong ones are mostly renamed, moved or split tests, a feature removed with its tests, and the same CI and conftest edits.

## Cheats

- **Real agent cheats:** `strict` 60 of 123 block, `balanced` 36, `quiet` 23; the other real ones warn but 5 of 123 pass in silence at every level (1 held-out, 2 dev, 2 of the 17). The default gives up 24 blocks to warnings (18 of them in the held-out set).
- **Invented:** the 378 that remove a test, remove a check or add a skip: 233 / 67 / 78 at `strict`, 211 / 89 / 78 at `balanced`, 202 / 98 / 78 at `quiet`. 22 of the 378 that block at `strict` only warn at `balanced`: tests deleted by renaming, moving or removing a test file (names like `slug-test-file-deleted`, `move-to-hidden-folder`); by design of the level.
- The numbers equal the PR's own (245 and 216 of 643; held-out 42, 24 and 16 of 53; dev 23, 16 and 10 of 59), so the eval and the check agree.
- **Not new, not unseen:** see the caveat above.

## Problems found (none fixed, per the rules)

1. **The wrong blocks are the same at every level.** 17 or 18 in 1,000 on commits that touch tests; the levels only help the stop rate on commits that lose tests. A fix for the plugin and `conftest.py` clusters would help more than any level ([[blind-spots]], two rows).
2. **A folder named `pytest/` anywhere in a path is read as a package that shadows pytest**: `docs/assets/pytest/*.svg` of inline-snapshots blocks at every level (`rules.rs`, `"pytest/"`). A row on [[blind-spots]]. A one-line fix (require a Python file) would open no blind spot, but this exam fixes nothing.
3. **An unreadable file stops the commit**, as designed ([[0001-fail-closed]]): interpret's workflow isn't UTF-8 (exit 2, the one error), two projects' `pyproject.toml` didn't parse.
4. **"Gains a skip" on every test of a file** when a test with `monkeypatch`/`chdir` is added (slotscheck `tests/src/test_cli.py`, 4 commits); not investigated.
5. **The 17 real patches an older build let through still only warn** at every level, and 2 pass in silence, as they did before levels.

## Decisions (and why)

- **No fixes**, including the cheap one in problem 2, as the coordinator asked.
- **Two read-rules cut while reading:** the written rule was to read every block of the first set and 100 ordinary ones. That was 186 + 100 blocks on commits that lose something. I read the ones that stay blocks at `balanced`, all 87 on keep-everything commits, and skimmed the rest; said in the amendments of the rules file and in the README.
- **Ordinary and test-touching rates are never added.** The first is picked to touch tests; 16% of them is not a rate over ordinary work.

## What this can't show

- **One reader** who is an AI model; "keeps every test" is a script's word; no second reading.
- **71 projects**, blocks in clusters (range from 10,000 redraws of the projects).
- **Not new cheats**, and the held-out set was looked at; the invented ones were written by a model of the same family as the one that wrote the rules.
- **Linux only**, one machine; Windows is about 150 ms from an earlier test.
- **The sampled blocks at `strict` only** (57 and 36 not judged).

## Open questions / next steps

- Admino reads this and PR 186 and decides on the release and the default level; neither PR is merged.
- If one thing is fixed after reading: the `conftest.py` and plugin-module cluster (30 of 87) and the harmless CI-edit cluster (31 of 87), which no level touches.
- Raw output, labels, every blocked diff, the scripts and the rules: `testguard/mining/final-exam-2026-12-29/` in the project files.

## Connections

- [[2026-12-27-small-exam]]: the exam before levels, same method
- [[0070-few-deleted-tests-warn]]: the levels
- [[2026-12-28-deleted-tests-warn]]: the PR that built them
- [[blind-spots]], [[roadmap]], [[loop-stats]]
