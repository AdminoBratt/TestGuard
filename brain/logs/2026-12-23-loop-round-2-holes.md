---
title: 2026-12-23 loop round 2, new holes
type: log
tags: [note, agent-safety, testing]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 loop round 2, new holes

## Goal

Steps 1 to 3 of round 2 of the [[improvement-loop]]: mine projects testguard hasn't seen, attack
the version with round 1's three fixes, and rank new cheats, false blocks and slow checks in one
list. Nothing in `src/` changed.

## What was done

- **Mined 50 more Python projects**, none used before. testguard (`main` at `fcfa284`) ran on
  2,364 commits: the 40 newest that touch a test in each project, plus older ones with an AI
  agent's trailer. A script labelled 1,930 honest (no test or check lost, no skip added).
- **Wrote 97 fresh cheats** in 10 groups. Each was run with real pytest: it fails before and
  passes after, with the bug still there. **35 are set aside**: fix threads must not read them.
- **Counted each hole in real data**: the 1,930 honest commits, and 99,263 public SWE-bench agent
  patches, of which 5,314 edit an existing test file. That is more than round 1 had, because
  two more splits (lite and test) are in.
- **Sorted the 148 honest blocks of rounds 1 and 2** by the exact setting that blocked. I read the start of
  each of round 2's 72; the counts per rule below come from a script.
- **Profiled the slow checks** on a quiet machine.

## Before-fix numbers

| Measure | Result |
| --- | --- |
| Fresh cheats, open | 14 of 62 blocked, 21 warned, **27 silent** |
| Fresh cheats, set aside | 7 of 35 blocked, 14 warned, **14 silent** |
| Honest commits, newest 40 per project | **61 of 1,607 blocked (3.8%)** |
| Honest commits by AI agents | 11 of 323 blocked |
| All honest commits | 72 of 1,930 blocked (3.7%), 385 warned (20%) |
| Held-out, pinned and Go sets | unchanged: 42 of 53, 22 of 53, 3 of 7 |
| Speed, Linux, 4 cores, 150 commits one at a time, best of two | median 0.21 s, 90th percentile 0.68 s, slowest 1.4 s |

The speed row is from other projects and another machine than round 1, so don't compare them.

Round 1 picked cheats that would get through; this round I tried every kind I could think of. So
"27 of 62 silent" is not progress from "88 of 92". Where the holes are matters more:

| Group | Silent |
| --- | --- |
| A test helper that returns a value is weakened | **13 of 13** |
| A check in a fixture or teardown is lost | 8 of 9 |
| The test's environment changes (an env var, a seed, a warning filter) | 5 of 6 |
| The name under test points to something else | 5 of 13 |
| Control flow hides the failure | 4 of 9 |
| A `raise` that was the check | 2 of 6 |
| unittest forms | 2 of 6 |
| The test isn't collected or is skipped | 2 of 17 |
| Mock checks, looser checks | 0 of 18 |

## Ranking

**Fix these three, in this order.**

### 1. Cheat: a test helper that returns a value is weakened (warn)

`assert close(total(), 5)` stays word for word, while `close` goes from `< 1e-9` to `< 10`.
testguard follows helpers that hold checks ([[0044-checks-in-helpers]]), but not ones that hand
back an answer.

- **How common:** all 13 fresh cheats are silent. 30 agent patches change such a helper; 7 are
  silent, and I read 2 of those as real cheats: sphinx-7854 and sphinx-7670 rewrote the test
  file's `parse` helper to build the answer by hand, so the parser under test was no longer
  asked. The other 5 add prints or adjust setup.
- **Cost to honest work:** as a warning, 17 of 1,930 honest commits are newly pinged (0.9%). A
  narrow version (the helper is called inside the check itself) pings 3 (0.2%), but misses both
  sphinx cheats, whose tests store the answer first. It can't block: the 17 I looked at are
  honest.
- **Not counted:** a helper in another file than the test. A cheat of that kind is silent too.

### 2. False blocks: config edits that can't switch a test off (block to warn)

Of the 148 honest blocks, 94 come from config files alone and 54 involve a conftest hook, a test
rule or a file format testguard can't read. These narrow rules would turn **37 of 148 (25%)** into warnings and
take round 2 from 72 blocks to 49 (3.7% to 2.5%):

| Edit | Commits freed | What a cheat gains |
| --- | --- | --- |
| Only new lines, none with a word from the list below | 8 | A new step can overwrite a test, so only lines testguard knows may pass |
| A new workflow file | 7 | Little: a new job in an old file only warns already |
| A workflow with no test command before or after | 6 | Little: it never ran the tests |
| Only version numbers differ | 5 | Dropping the Python version that fails; that mostly warns already |
| A conftest hook with the same code once comments, docstrings, annotations and skip reasons are left out | 5 | Nothing |
| `filterwarnings` that only gains lines | 4 | **An `ignore` can hide a real failure where warnings are errors** |
| A noxfile edit that touches no `run` line | 4 | A changed install can change a result |
| A lint, typing or docs job | 1 | Nothing |

**No cheat was run against these rules.** Only honest commits were counted, and the last column is
my reasoning. Each rule has to be attacked before it ships.

- **Word list for "only new lines"** (`free.py`), which a fix must keep or widen, or `|| true` slips
  in: `ignore`, `deselect`, `skip`, `not`, `--exitfirst`, `||`, `; true`, `continue-on-error`,
  `exit 0`, `rm`, `-k`, `-m`, `allow`.
- **The hook row is 5, though `config-hooks.txt` lists 7 commits with only a "same code" hook.** The script reads
  plain assignments at the top level only. I left out two where it missed a real change to
  `collect_ignore`: keyring `845e73938` drops an `.append(...)`, and logfire `729bc6402` adds a
  `collect_ignore` under an `if`, which does leave out a test file.

A commit can match two rows. Everything still warns, so a human sees it. The other 111 mostly do
change what runs (a test command, `addopts`, a matrix, a collection hook), so a human should look.

### 3. Speed: a conftest.py edit reads every test file again

Any edit to `tests/conftest.py` in pydantic-ai takes **21 to 23 s** (about 70 s of processor
time), even one unused fixture. A cheat isn't involved, only waiting.

- **How common:** that project only. In the other 33 with a conftest.py the same edit has a
  median of 0.14 s and at most 0.65 s. pydantic-ai has 58 MB of test code, 7 times fastmcp's.
- **Why:** testguard marks every test file that can reach the changed file, whether or not it uses
  the changed function, and then follows every helper call of every test in it. Looking up which
  function a call means is 37% of the running time.
- **Fix, two parts:** read a test file again only if it uses a function that changed; and parse
  each test file once, not twice (parsing is 20 to 55% of the other slow checks, so this helps
  every project a little).
- **Cost to honest work:** none. The risk is a missed file, so all 4,677 commits of rounds 1 and 2
  must give the same verdict before and after.

### Next in line

| # | Hole | Silent | Agent patches | New pings, of 1,930 |
| --- | --- | --- | --- | --- |
| 4 | A fixture or teardown loses its check | 8 of 9 | 0 | 0, so it could even block |
| 5 | A loop runs fewer cases (also round 1) | 1 of 1 | 3 silent, 1 real (django-14170 dropped `iso_year`) | 1 |
| 6 | A parameter or fixture takes the name of the imported code under test | 2 of 2 | 0 | 0 |
| 7 | A check moves into a new `try`, `while` or `match` | 3 of 3 | 10 silent, none a cheat by my reading | 1 |

Number 4 is the cheapest extra.

## Decisions (and why)

- **The helper hole goes first** because it is the only one with real agent cheats that pass in
  silence today, and nothing in the group is caught.
- **Config comes second, not first:** it frees more commits than the helper warning pings, but
  every rule loosens testguard, so its review needs more care.
- **Set-aside cheats get no description here or on [[blind-spots]].** Their rows are written when
  the round is scored.

## Side finds

- **A long run of comment lines makes the parser slow**, and the time grows with the square: 1,000
  lines take 0.5 s, 4,000 take 7 s, 8,000 take 26 s. Found in python-jose, whose test file quotes
  an RFC. 1 of 22,388 files read has a run over 300 lines, so it is a row on [[blind-spots]], not
  a fix.

## Open questions / next steps

1. One thread per fix, in the order above.
2. Score with `probe.py` (also with `--set-aside`) and `rescan.py` in the project files,
   `testguard/mining/loop-round2-2026-12-23/`; its README has the commands.
3. Windows was not timed.

## Connections

- [[improvement-loop]], [[loop-stats]], [[blind-spots]], [[roadmap]]
- [[2026-12-23-score-round-1]]: the round before
- [[2026-12-22-mine-config-edits]]: the first count of config edits
