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
| 7,052 honest commits | 929 block | **933 block**, 4 of them new (of the 5,733 in the round's count: 144 to 146) |
| Slow list, total (no commit over +10%) | 5.55 s | 5.73 s |
| Typical Python change, ordinary list | 82 ms median | 84 ms median |

- **8 of the 100 commits on the ordinary list are over 10% slower**; the list as a whole is 2% slower, and the limit is on the whole.
- **Every newly blocked honest commit was read.** 4 block that only warned, and none is wrong. dspy `fc1170a9f`: a shared fixture now skips on Python 3.14. peft `877b393d7`: a shared test body gains a `pytest.skip`. twisted `9ef85353d`: two classes lose their mixin, and 3 tests each stop running, which looks like an accident. GitPython `2d6d27a0e`: a test really loses 2 of its 3 checks, seen now because its base class is found through the package. 11 more blocked already and get another finding; I read those too.
- **The first full run found two faults, both fixed.** `skipif("sys.platform …")`, a condition written as text, counted as no condition and blocked keyring `1054a5319` wrongly. And two classes of the same name
  made pymc `008f818e2` give another finding from run to run, because Rust's `HashMap` has a random order; the list now follows the file.
- **How often honest commits do this:** over all 7,052, a class that stops running an inherited test shows up in 3 commits (twisted, asyncssh, mutagen), and only twisted's was not blocked for something else.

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
