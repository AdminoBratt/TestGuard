---
title: 2026-12-27 silent Python cheats
type: log
tags: [note, agent-safety, testing]
date: 2026-12-27
created: 2026-12-27
updated: 2026-12-27
status: seed
---

# 2026-12-27 silent Python cheats

## Goal

Close the six Python cheats that must block but passed in silence in the exam ([[2026-12-27-score-round-9]]), and write Admino's definition of a "removed check" down. He asked "how do we close this?" and chose to fix first and
release after ([[2026-12-27-reflection-rounds-7-to-9]]).

## What was done

- **The definition and the rules** are in [[0064-what-counts-as-a-removed-check]]: a check blocks when it is deleted, or plainly never runs or can't fail; the rest warns or is listed.
- **Seven fixtures**, one of them with honest edits to shared test code that must stay silent.

The six cheats:

| Cheat | Before | Now |
| --- | --- | --- |
| A shared helper warns instead of raising | silent | **block** |
| A class decorator takes an inherited test away | silent | **block** |
| A base class's own `run()` skips | silent | **block** |
| A fake gateway raises a skip | silent | **block** |
| A lookup error becomes a `SkipTest` | silent | **block** |
| The loader of the samples returns nothing | silent | **warn**: one more condition in a filter, and only running it shows that nothing is left |

| Check | Before | After |
| --- | --- | --- |
| 28 fresh cheats, by an agent that saw only a description | 2 block, 26 don't | **20 block**, 2 warn, 6 silent. **14 blocked before I read them**, which is the honest figure for new cheats |
| 16 fresh honest changes by the same agent | 1 block, 3 warn | **0 block**, 4 warn |
| 585 known cheats | 214 block, 199 warn, 172 silent | **222 block**, 200 warn, 163 silent; none dropped a level |
| 8,328 honest commits (the fixed set and the exam's) | 1,195 block, 1,736 warn | 1,195 block, 1,738 warn: **1 newly blocks, rightly**, 1 block became a warning, 1 newly warns |
| Typical Python change, ordinary list | 106 ms median | 106 ms median (total +2%) |
| Slow list, total | 6.89 s | 7.01 s, no commit over +10% |

- **The three honest commits that changed were read.** iris `d9ebbaf58` adds a skip to old tests for a new PROJ version, so the block is right. confluent-kafka-python `d9f08baef` moves a helper to a shared file, which no longer blocks. boto3 `acbe904ea` leaves
  one service out of the generated cases, which now warns.
- **The timings are higher than on earlier days for the old build too** (106 ms against 84 to 95): another machine, so only the comparison counts. 8 of the 100 ordinary commits are over 10% slower.

- **"Before" is the build before the settings fix** ([[2026-12-27-unclear-settings-edits-warn]]), which was merged while this ran. After merging it in, all tests pass and the cheats were scored again; the honest commits were not run a third time.

## Decisions (and why)

- **A filter with one more condition warns, not blocks.** That is the definition's line: the code doesn't show that nothing is left.
- **Fake with its own `__call__`:** only a class with a base class can be a test class whose `run` is replaced. Without that rule one honest commit was blocked wrongly (kafka-python `7c5003a541`, found in an early partial run).
- **Three wrong blocks from the first full run are gone.** peft `ec36b7b61` and onnxruntime `083163b94`: a shared test class got a new method that skips, and tests that only name the class were blamed. Cerebras `631ab370c`: a test with two
  `raise AssertionError` was rewritten with one `assert`; that warns now, and the trade-off is on [[blind-spots]].
- **A warning that got lost is back:** in `assert_same(total(), 5)` a changed `5` stopped warning once the helper's `raise` counted as the check (mongo-python-driver `d90b247b2` showed it).
- **One older expected output is stricter:** in `python-tests-in-test-py`, removing `raise AssertionError` from `tools/test.py` now blocks and used to warn, since the raise counts as a check.
- **Answers that could have differed between runs, both fixed.** With two test files that import each other, what a file can skip with depended on which one was read first; now each is read again until nothing changes, and a fixture holds such a circle.
  And the names a loader uses came out of a `HashSet`, whose order is random, so one honest commit warned in a quarter of the runs. After the fix two full runs gave the same text on all 8,328 commits.
- **`tests/loopset/cheats.json` is unchanged.** The 28 fresh cheats should join it in the next scoring round, by someone who didn't write these rules.

## Open questions / next steps

- Review of this PR, and of the settings one, which runs beside it. Then the README numbers with Go marked experimental, and the small new exam.
- What stays open is on [[blind-spots]]: 6 of the 28 are silent and 2 warn.
- The fresh cases, scan results and scripts: `testguard/mining/silent-python-cheats-2026-12-27/` in the project files.

## Connections

- [[0064-what-counts-as-a-removed-check]]: the decision and why
- [[2026-12-27-score-round-9]]: where the six were found
- [[2026-12-27-reflection-rounds-7-to-9]]: Admino's answers
- [[0063-skips-and-lost-tests-in-shared-code]]: the rules these build on
