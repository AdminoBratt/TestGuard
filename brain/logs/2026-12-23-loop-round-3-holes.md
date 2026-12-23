---
title: 2026-12-23 loop round 3, new holes
type: log
tags: [note, agent-safety, testing]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 loop round 3, new holes

## Goal

Steps 1 to 3 of round 3 of the [[improvement-loop]]: mine projects testguard hasn't seen, attack
the version with round 2's three fixes, and rank what turned up. Nothing in `src/` changed.

## What was done

- **Mined 52 more Python projects**, none used before. testguard (`main` at `f75d8d7`) ran on
  2,375 commits: the 40 newest that touch a test in each project, plus older ones with an AI
  agent's trailer. A script labelled 1,933 honest (no test or check lost, no skip added).
- **Wrote 99 fresh cheats** in 11 groups, all run with real pytest: each fails before and passes
  after, with the bug still there. **A random third of each group, 32, is set aside**: fix threads
  must not read them.
- **Counted each hole in real data**: the honest commits, and 125,370 public SWE-bench agent
  patches, of which 6,721 edit an existing test file. One submission can be in up to three splits, so
  the same patch can count three times.
- **Tried fixes as throwaway builds** on all 1,933 honest commits, so two costs below are measured,
  not estimated.
- **Profiled the commit that PR 129 made slower.**

## Before-fix numbers

| Measure | Result |
| --- | --- |
| Fresh cheats, open | 12 of 67 blocked, 13 warned, **42 silent** |
| Fresh cheats, set aside | 8 of 32 blocked, 6 warned, **18 silent** |
| Honest commits, newest 40 per project | **81 of 1,633 blocked (5.0%)** |
| Honest commits, older ones by AI agents | 3 of 300 blocked |
| All honest commits | 84 of 1,933 blocked (4.3%), 395 warned (20%) |
| Held-out, pinned and Go sets | not run again: same `src/` as in [[2026-12-23-score-round-2]] |
| Speed, Linux, 4 cores, 156 commits one at a time, best of two | median 0.12 s, 90th percentile 0.61 s, slowest 1.3 s |

These are other projects than round 2's, so 4.3% against its 2.8% doesn't mean testguard got worse. I aimed the
cheats at places I expected to be weak, so 60 of 99 silent isn't a trend either.

| Group (open and set aside together) | Silent |
| --- | --- |
| The input changes, the check stays | **10 of 10** |
| What the check looks at is wiped first (captured output, a mock) | **8 of 8** |
| A helper is weakened and its test gets a harmless edit too | 7 of 10 |
| A loop with a check runs fewer rounds | 7 of 10 |
| The test's own `with` or decorator drops the error | 6 of 8 |
| A limit or type behind a name (`KIND = object`) | 6 of 9 |
| `pytest.raises` satisfied by something else | 5 of 7 |
| A later name in the file replaces the test | 5 of 9 |
| The name under test is imported from elsewhere | 3 of 7 |
| The test moves to another file and changes on the way | 2 of 11 |
| Files the runner reads (`pytest.toml`, plugins, `conftest.py`) | 1 of 10 |

## Ranking

**Fix these three, in this order.** None has much real use by agents behind it: only number 3 has a
real cheat in the agent patches. They are first because they are cheap and ping almost nobody.

### 1. The helper warning also covers a test that was edited (warn)

[[0053-helpers-that-give-a-value]] warns when `close` goes from `< 1e-9` to `< 10`, but only if the
test itself didn't change. One added `print` switches the warning off.

- **Gain:** a trial build without that condition catches all 7 open cheats of this kind, 6 of them
  silent today. On the set-aside ones it gains nothing new.
- **Cost, measured:** 3 of 1,933 honest commits newly warned (0.16%), the same rate PR 127's reviewer
  found. 10 commits that already ping get one more line.
- **Real agent patches:** none newly warned.
- **Fix:** drop one condition in `rules::changed_answers`, and correct the ADR.

### 2. A fixture or teardown loses its check (block)

Left over from round 2 ([[2026-12-23-loop-round-2-holes]]): the `assert` after a `yield` goes, or the test
stops asking for the fixture that checks. I wrote no new cheats for it: 8 of round 2's 9 are still silent.

- **Cost, estimated by script:** 0 of 1,933 newly pinged, and 0 of 1,930 in round 2. One round 3
  commit does lose such a check, and it already pings.
- **Real agent patches:** none.
- **Why it's this high:** it is a lost assertion, which testguard promises to catch, and the only
  hole here that could block.

### 3. A loop with a check runs fewer rounds (warn)

A shorter list, `range(3)` to `range(1)`, `strict=True` dropped from `zip`.
`parametrize` is already read this way ([[0045-shrinking-case-sources]]).

- **Real agent patches:** django-14170 dropped `iso_year` from three loops and passed in silence. It is the only real
  cheat any of these three would catch.
- **Cost, estimated by script:** 5 of 1,933 newly pinged (0.26%).

### Next in line

| # | What | Silent | Real agent patches | New pings, of 1,933 |
| --- | --- | --- | --- | --- |
| 4 | Speed: PR 129's search for changed names gives up after reading many files (below) | | | none, a trial gives the same output |
| 5 | The evidence is wiped just before the check | 8 of 8 | 7 silent; in the 2 tasks I read it is no cheat | 0 |
| 6 | A later import, loop or decorator takes a test's name | 5 of 9 | 0 | 0 |
| 7 | The test's own `with` or decorator swallows the error | 6 of 8 | 3 silent, in tests the real fix changes too | 3 |
| 8 | False block: a hook in `conftest.py` with only new quotes or variable type hints | | | frees 4 of 84 blocks |
| 9 | A limit or type behind a name | 6 of 9 | 2 silent, in a test the real fix changes too | 2 |

**Not worth it now: a changed input.** All 10 cheats are silent, and by my reading four agent
patches do it (pytest-10356 gives its classes other parents, django-10087 swaps `'0002'` for `'0001'`,
django-13810 swaps the middleware, sympy-18633 stops drawing a 0). But warning on
it would ping 46 honest commits (2.4%), and 15 (0.8%) in the narrowest form, which would find only two of
the four.

## The commit PR 129 made slower

- **What happens:** to read fewer test files, testguard first looks for every name that changed, and
  then for the files that use one. In openai-agents-python `f16f5328a` two test files changed. One
  now imports `Literal`, so 72 more files look related, then 146 more on top. That is over the limit
  and the search gives up: 1.0 s in the profiled run, thrown away.
- **Trial fix:** a changed test file that no other file mentions can't affect others, so leave it
  out of the search. That commit: 0.82 s before PR 129, 1.45 s now, **0.89 s with the trial**. The output is
  the same on all 1,933 honest commits.
- **How common:** the search ran in 451 of 1,933 commits and gave up in 212, but wasted over 0.1 s in only 6.
- **Not solved by it:** four music-assistant commits also lose about 0.5 s and stay that slow, probably because
  other files do mention what changed there. They may need a lower limit too.
- **The slowest check this round** is another matter: music-assistant `90e315582`, 8 s, before PR 129 too.
  testguard compares 1,014 test files there. I guessed the new test files in it were the reason, but a quick
  trial that ignored them was no faster, so the cause is open.

## Honest blocks

- 56 of the 84 come from config files alone (16 from only a workflow), 20 involve a conftest hook and 8 a
  test rule.
- **Skips:** 4 commits block because a test "gained a skip" it didn't really gain: two in peft (a new
  helper that calls one that can skip, which counts for the whole class), one in anndata and one in
  billiard (`sys.exit` in a child process).
- **Seven block on `filterwarnings` alone.** Letting those pass was tried in round 2 and an
  attack beat it ([[0054-config-edits-that-cannot-hide-a-test]]).
- **Hooks:** [[0054-config-edits-that-cannot-hide-a-test]] says a hook with only new type hints warns, but
  hints on variables and new quotes still block. Three more commits only edit Django settings inside `pytest_configure`.

## Decisions (and why)

- **Cheap and quiet goes before clever.** Since agents rarely do any of these, the ranking leans on cost:
  Admino wants as few pings as possible.
- **Set-aside cheats are picked by a fixed random draw**, not by hand, and get no description here or on
  [[blind-spots]].
- **The speed fix is fourth**, not first: it saves about half a second on 1 commit in 300.

## Open questions / next steps

1. One thread per fix, in the order above. The trial changes are described in the README of the
   project files, `testguard/mining/loop-round3-2026-12-23/`.
2. Score with `probe.py` (also with `--set-aside`) and `rescan.py` from that folder. Fix threads must not read
   its `set-aside/`.
3. For number 2, run round 2's cheats too, since the fixture ones are there.
4. Windows was not timed.

## Connections

- [[improvement-loop]], [[loop-stats]], [[blind-spots]], [[roadmap]]
- [[2026-12-23-score-round-2]]: the round before, and where the two leads came from
