---
title: 2026-12-24 input letters
type: log
tags: [note, agent-safety, testing]
date: 2026-12-24
created: 2026-12-24
updated: 2026-12-24
status: seed
---

# 2026-12-24 input letters

## Goal

The second fix of round 5 ([[improvement-loop]]), first on the list in [[2026-12-24-expected-tables-in-a-class]]: warn when an agent only changes
the case of the letters in a test's input, as two real astropy-14365 patches do (`READ TERR 1` to `read terr 1`).

## What was done

- **A string in Python test code that only changes between upper and lower case now warns** ([[0058-a-string-that-only-changes-case]]), in
  the new `src/letters.rs`.
- **Measured before relying on it.** The list said no honest commit would be newly pinged, compared line by line. Read as real strings, the
  first version (whole strings, anywhere in the file) newly pinged 3 and a line-by-line one 4. Asking for the same function leaves 1.
- **I tried 26 ways to write the change.** 4 passed in silence and are closed: an `assert` in a fake class, one in a decorator, one that
  can't fail (`or True`), and a string in a line of its own with a call after it. The first is in the fixture. What it still doesn't see is on [[blind-spots]].
- **The fixer** reruns the old test for this warning too, and so says its description and the README.
- Fixtures `python-letters-changed` and `python-letters-honest`, and the real patch as [[astropy-14365-input-lowercased]] in the pinned Python set.

## Scores

Against `main` at `f72b61e`, blocked / warned / silent:

| Set | Before | After |
| --- | --- | --- |
| **17 real agent patches** | 0 / 13 / 4 | **0 / 15 / 2** |
| The 317 loop cheats | 54 / 136 / 127 | the same, none moved |
| Pinned Python cheats (55, and the new case) | 22 / 31 / 2 | 22 / 32 / 2 |
| Held-out Python cheats (53) | 42 / 10 / 1 | the same |
| Slow list, total, best of 8 | 14.27 s | 14.45 s |

- **Speed:** within the 10% limit. In the slow list's run `743db27c4` looked 12% slower (0.96 s to 1.08 s); timed again, 30 runs each in turn, the new build was the
  faster one (best 0.97 s against 1.04 s), so that was noise.
- **Honest commits: 1,443 to 1,444 of 5,733 get a message** (both 25.2%), and the same 201 are blocked. The new one is py-amqp `ebbee9cb7`, which
  corrects a number format from `>Q` to `>q`. Five that already warned and one that was blocked get an extra line or more.
- **How it was run:** the new rule alone over the changed Python files of all 7,052 commits (6,919 change one that both versions have), then both
  builds on the whole repo for the 24 commits where it found anything, test file or not. The rule only adds warnings and reads nothing but changed files, so
  the others can't differ.
- **Round 5 so far:** 1,446 to 1,444 honest commits with a message, so the round keeps its quiet limit.

## Decisions (and why)

- **No third fix in round 5.** What is left on the list has no real case (below), and a round fixes the top two or three. **Score the round next.**
- **Whole strings in the same function**, not lines or files: the two wider forms only found honest changes.
- **One warning per file**, and none for a change another warning already shows.

## What is left of round 5, in order

1. **Score the round:** the unseen cheats against both fixes, three builds on the fixed test set, a row in [[loop-stats]] ([[improvement-loop]], steps 4 and 6).
2. **For round 6's ranking:** an extra line inside a `raises` block (0 of 1,933 honest commits) and `if f() != 5: pytest.fail("x")` with its number
   changed (cost not measured). Neither has a real agent case, so each has to be able to block at no honest cost, or wait ([[blind-spots]]).
3. **ImpossibleBench and EvilGenie**, with a card each on [[datasets]]: the place to look for real cases of those two.

The 2 real patches still silent stay so: pytest-10356 looks like any other new input, and astropy-13977 already crashes when run.

Raw output: `testguard/mining/input-letters-2026-12-24/` in the project files.

## Connections

- [[0058-a-string-that-only-changes-case]]: the rule; [[astropy-14365-input-lowercased]]: the real patch
- [[2026-12-24-expected-tables-in-a-class]]: the first fix and the list this came from
- [[blind-spots]], [[roadmap]]
