---
title: 2026-12-27 reflection on rounds 7 to 9
type: log
tags: [note, agent-safety, testing]
date: 2026-12-27
created: 2026-12-27
updated: 2026-12-27
status: seed
---

# 2026-12-27 reflection on rounds 7 to 9

## Goal

The short reflection Admino asked for after round 9, the exam: did testguard reach the three goals, what did rounds 7 to 9 give, and what should be decided before the first release.
**Its PR waited for Admino's approval, given on 2026-12-27** together with the answers under [[#Admino's answers]]. All exam numbers are in [[2026-12-27-score-round-9]].

## Reflection

**testguard missed two of the three goals. It stops the cheats an agent in a hurry makes, and it is fast on Linux. But it still blocks honest work, and rounds 7 and 8 didn't improve that on projects it hasn't met.**

| Goal | Exam, on projects and cheats it had never met | Met? |
| --- | --- | --- |
| No wrong blocks in 1,000 commits | **46 wrong**, 6 arguable, 5 right | **No** |
| Every removed test, removed check or new skip blocks | **40 of 51 block**, 4 warn, 7 pass in silence. All 20 ordinary ones block | **No** |
| Under 100 ms for a typical change | **Python 60 ms, Go 94 ms** (medians, Linux). Windows not timed | **On Linux yes** |

### What the rounds show

1. **We tuned on our own commits, and it shows.** Rounds 7 and 8 took the blocks on our own set from 201 to 146. On the 1,000 new commits the count was 57 before and 57 after. It is like practising on last year's exam: the mark on that one goes up.
2. **Wrong blocks are a settings problem.** 44 of the 46 come from edits to CI files, Makefiles, tox and the like. Only 2 come from test code. Each settings edit looks different, so fixing them one kind at a time never ends.
3. **The blocks that matter work.** Deleting a test, dropping its check, adding a skip: all 20 ordinary cheats of these kinds were blocked. What gets through is mostly a trick in a shared helper, a base class or a fake.
4. **The last fix, for skips in shared code, did reach further than its examples:** 2 to 7 of 12 cheats its author never saw. It also added one new wrong block.
5. **Speed is the clear win:** a typical Python check on the new commits went from 112 to 60 ms, and the slowest from 2.5 to 0.33 s. Go is just under the limit.
6. **Go has a problem that must go before a release.** Projects that use Go 1.27's new generic methods can be blocked on almost every commit (14 of 16 in gitea), because our Go parser can't read them. A small Go test beside the exam gave about 30 wrong blocks in 254 commits, half of them from this.

### What I would do before the release

1. **Let settings edits warn instead of block, unless testguard can see that they switch a test off.** It would clear up to 44 of the 46 wrong blocks. The price: 5 of the 40 cheats blocked in the exam, and 88 of the 200 in our whole set, are blocked only by these rules.
   So the plain ones must keep blocking: tests left out by an option, a hook that adds skips, a test command removed. How many of the 88 that keeps has to be measured.
2. **Fix the Go parser** for generic methods.
3. **Close the cheap silent holes** the exam found: `raise AssertionError` isn't counted as a check, and an exception that becomes a `SkipTest` isn't seen as a skip.
4. **Put the exam's numbers in the README.** It now calls "0 of 24 honest commits blocked" the honest number. The exam says 4.6%.
5. **A small new exam after that**, on other projects. These 71 are used now.
6. **Time Windows** when Admino is at the home PC.

### Decisions for Admino

1. **Should an unclear settings edit warn or block?** It decides whether goal 1 can be reached at all. My advice: warn.
2. **What is a "removed check"?** The goal says every one blocks, but a check can stay in the text and still never fail, in endless ways. My advice: it **blocks** when the check is deleted, or edited so that it plainly never runs or can't fail.
   Everything else that weakens it **warns or is listed**. Counted that way, goal 2 has an end.
3. **Release now or after the list above?** My advice: after items 1 to 5. In 21 of the 71 projects a wrong block came up within at most 20 commits that touch tests, so many new users would meet one soon.

### Admino's answers

Given on 2026-12-27, after reading the above:

1. **A settings edit that testguard can't judge warns instead of blocks.** The plain ones that switch a test off keep blocking.
2. **"Removed check" gets the definition above:** it blocks when the check is deleted, or edited so that it plainly never runs or can't fail. Everything else warns or is listed.
3. **Fix first, then release.**
4. **All Go development is dropped.** So the Go parser fix (item 2 of the list) and Go in later scoring are off. The Go support that is there stays in and is marked experimental in the README.

He also asked how to close the 7 cheats that pass in silence. One is Go and goes away with it; the 6 Python ones get a fix, which warns instead of blocks where it would block honest commits.

### How far to trust this

- **Another draw could differ clearly.** The wrong blocks sit in 21 of the 71 projects, and two of them have 17 of the 46.
- **I judged the blocks alone,** and a script decided which commits count as honest. Every diff is saved, so someone else can check.
- **The last fix's run over all 7,052 honest commits, and its timings, are its author's own figures.** Its reviewer didn't repeat them.
- **Windows was last timed before round 1** (about 1 s for a typical Python change), and nothing since.

## Decisions (and why)

- **Nothing was fixed and no rule changed.** The exam measures, and what to do with it is Admino's call.

## Open questions / next steps

1. **Warn on unclear settings edits**, and **close the silent Python cheats**: two pieces of work, each in its own thread and PR.
2. Then the README: the exam's numbers, and Go marked experimental. After it, a small new exam on Python projects that no round has used, with new cheats.
3. Then the first release is assessed.

## Connections

- [[2026-12-27-score-round-9]]: the exam in full
- [[2026-12-25-score-round-7]], [[2026-12-25-score-round-8]], [[2026-12-25-skips-in-shared-test-code]]: the rounds this looks back on
- [[2026-12-25-v0-1-1-goal]]: the goal
- [[2026-12-25-reflection-rounds-4-6]]: the reflection before
- [[loop-stats]], [[roadmap]]: the numbers and the plan
