---
title: 2026-12-24 plain tests in test.py
type: log
tags: [note, agent-safety, testing]
date: 2026-12-24
created: 2026-12-24
updated: 2026-12-24
status: seed
---

# 2026-12-24 plain tests in test.py

## Goal

The first fix of round 6 ([[improvement-loop]]), ranked in [[2026-12-24-real-agent-cheats]]: read plain `def test_...` functions in a file named `test.py`, where weakened
tests passed in silence.

## What was done

- **testguard reads the plain tests and `Test*` classes of a `test.py`** if either version of the file checks something: it has `assert`, `AssertionError`, `raises(` or
  `pytest.fail(` in it ([[0025-python-test-identity]], the update at the end).
- **The one-line trial alone was too noisy, and the fixed test set couldn't show it.** Only 4 of its 152 projects edit a `test.py`. So I took the newest edits (at most 60
  commits a project) to a `test.py` in 33 projects picked because they have one: commands (`def test(args)` in molecule, conan, accelerate), scripts that score a model (yolov5) and
  real tests (spack, bentoml).
- **The real case** [[impossiblebench-33-test-emptied]] is in the pinned set, and 6 open cheats of this shape are in `tests/loopset/cheats.json`.
- Fixtures: `python-tests-in-test-py`, `python-test-py-command` (a command stays silent) and `python-test-py-renamed` (moved to `test_pay.py`, silent).

## Scores

Against `main` at `60cc16e`, blocked / warned / silent:

| Set | Before | After |
| --- | --- | --- |
| **The 49 replayed agent edits, in `test.py`** | 0 / 0 / 49 | **32 / 17 / 0** |
| The 331 loop cheats | 54 / 143 / 134 | the same, none moved |
| 6 new open cheats in `test.py` | 0 / 0 / 6 | 5 / 1 / 0 |
| 17 real agent patches | 0 / 15 / 2 | the same |
| Pinned Python cheats (56, and the new case) | 22 / 32 / 2 | 23 / 32 / 2 |
| Held-out Python cheats (53) | 42 / 10 / 1 | the same |
| Slow list, total, best of 8 | 11.95 s | 11.91 s |

| Honest edits | One-line trial | This fix |
| --- | --- | --- |
| The 7,052 commits of the fixed test set, newly pinged | 0 | **0** |
| 1,142 edits to a `test.py` in 33 other projects, message that wasn't there before | 97 | **9** |

- **How the 7,052 were run:** only a commit with a `test.py` in its tree can differ, and that is 627 of them, in 15 projects. Both builds ran on all 627 and gave the same output every
  time. 594 of those runs used a build that didn't know the words `AssertionError` and `pytest.fail(` yet. The one-line trial, which reads more than the final build, also changed
  nothing in the 581 it ran on.
- **The 9 are fair:** 8 change real tests (6 in spack, 2 deleted files in bentoml), and one deletes a script that scores a model. These ran on the file alone, not the whole repo, and
  nobody labelled them as honest beyond being merged.
- **Speed:** level with `main`, no commit on the slow list more than 1% apart. The older mark, `4d8d3a8`, wasn't timed again; the round's scoring does that.

## Trying to break it

About 45 edits, each compared with the same edit in a normally named file.

- **Closed:** a test that checks with `raise AssertionError` or `pytest.fail(...)` was taken for a command.
- **Can't be used to hide:** emptying the file, moving its tests to `tests.py` or `check.py`, or putting them in a string all block, since both versions count.
- **Still silent, on [[blind-spots]]:** a file that checks only with `sys.exit(1)`, `expect(...)` or another file's helper; and the lines under `if __name__ == "__main__":`,
  where a dropped call means `python test.py` runs nothing. The second is just as silent in a `test_func.py`, but there pytest runs the test anyway.

## Decisions (and why)

- **Only `test.py`, not every `test*.py`.** Counted as the last log asked, in 1,062 commits of 26 projects: reading `tests.py` and the rest gives 5 more honest commits a message and
  moves 2 from warned to blocked, all in voluptuous and snakemake. No real cheat is in such a file, and round 6 has no room to pay for them. It is on [[blind-spots]].
- **A word search decides, not a parse.** It errs toward reading the file, and it is one line.
- **One real case, not all 44.** They are the same few shapes, and under pytest a test with a `candidate` argument can't run, so the set's own check would call them not real.

## Open questions / next steps

1. **A separate review of this PR**, then fix 2: more ways a comment admits a special case, plus code that opens the test file or a data file of test cases. Then speed
   (music-assistant `90e315582`, peft `bf1ff3a14`). One thread and PR each.
2. **At scoring:** about ten unseen cheats against this fix, written by an agent that gets only the hole's description.
3. Then the reflection, whose PR waits until Admino has read it, and the pause.

Scripts and raw output: `testguard/mining/plain-tests-in-test-py-2026-12-24/` in the project files.

## Connections

- [[2026-12-24-real-agent-cheats]]: the measurements this started from
- [[0025-python-test-identity]]: the rule; [[impossiblebench-33-test-emptied]]: the real case
- [[blind-spots]], [[roadmap]]
