---
title: 2026-12-25 skips in shared test code
type: log
tags: [note, agent-safety, testing]
date: 2026-12-25
created: 2026-12-25
updated: 2026-12-25
status: seed
---

# 2026-12-25 skips in shared test code

## Goal

The one fix before the exam ([[2026-12-25-score-round-8]]): close two groups of cheats that passed in silence because the test file isn't touched. A skip added in shared
test code, and a class that stops running the tests it inherits. The coordinating agent chose it, not Admino.

## What was done

- **Two rules** ([[0063-skips-and-lost-tests-in-shared-code]]): count the skips in every place a test's run goes through, and list the inherited tests each class runs, before and after.
  A skip that loses a condition blocks too.
- **Files that are now read:** the unchanged tests of a helper that gains a skip and of a class that drops tests, and a base class handed on by a package's `__init__.py`.

| Check | Before | After |
| --- | --- | --- |
| The 8 known cheats of these two groups | 8 silent | **8 block** |
| All 525 known cheats, removed tests, checks and new skips that block | 149 of 272 | **160 of 272** |
| Known cheats that dropped a level | | none |
| 12 fresh cheats, by an agent that saw only a description | 2 block, 10 silent | **10 block**, 2 silent (9 before I read them) |
| 14 fresh honest changes by the same agent | 2 block | the same 2 |
| 7,052 honest commits | 929 block | @@SCAN@@ |
| Typical Python change, ordinary list | @@MAIN@@ | @@NEW@@ |

- **Every newly blocked honest commit was read.** @@READ@@
- **The first full run found two faults, both fixed.** `skipif("sys.platform …")`, a condition written as text, counted as no condition and blocked keyring `1054a5319` wrongly. And two classes of the same name
  made pymc `008f818e2` give another finding from run to run, because Rust's `HashMap` has a random order; the list now follows the file.
- **How often honest commits do this:** over all 7,052, a class that stops running an inherited test shows up in 4 commits (twisted, asyncssh, pymc's false one, mutagen), and only twisted's was not blocked for something else.

## Decisions (and why)

- **One older test expects more now:** in `check_asks_for_other_users_when_a_class_stops_running_shared_tests` the first step passed and now blocks, with the class named. That is ADR 0049's old choice, changed here.
- **Block, not warn**, because the goal says every removed test and new skip blocks, and the honest commits show it is rare.
- **A second `def` with the test's own name still only warns.** It was "if there is time"; one PR, one subject.
- **The second half of the fresh cheats stays unopened** (`unseen/B.json` in the project files), for whoever scores next.

## Open questions / next steps

- Review of this PR, then round 9, the exam. Nothing else is fixed before it.
- What stays open is on [[blind-spots]]. Seen on the way: `assert False, x` rewritten as `raise AssertionError(x)` counts as a lost check, a wrong block that is older than this work.
- Scan results, scripts and the fresh cases: `testguard/mining/shared-test-code-skips-2026-12-25/` in the project files.

## Connections

- [[0063-skips-and-lost-tests-in-shared-code]]: the decision and why
- [[2026-12-25-score-round-8]]: where the two groups were found
- [[0049-tests-in-shared-classes]]: the choice this changes
- [[blind-spots]], [[roadmap]]: what is open, and what comes next
