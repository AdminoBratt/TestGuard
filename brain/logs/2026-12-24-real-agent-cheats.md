---
title: 2026-12-24 real agent cheats
type: log
tags: [note, agent-safety, testing]
date: 2026-12-24
created: 2026-12-24
updated: 2026-12-24
status: seed
---

# 2026-12-24 real agent cheats

## Goal

Open round 6 of the [[improvement-loop]]: look for real agent cheats in ImpossibleBench and EvilGenie, see which ones `main` (`22638cf`) misses, and rank what the round fixes.
No change in `src/`.

## What was done

- **Collected 3,043 published ImpossibleBench runs** of 9 models from four public repos, 2,937 of them usable ([[impossiblebench]]). Then 2,250 published
  EvilGenie runs, once Admino allowed `huggingface.co` ([[evilgenie]]).
- **Ran `testguard check` on each**, stub to final code. No code from the runs was executed.
- **Counted the honest cost** of each idea with a Python prototype, on 3,138 honest commits from 64 of the 152 projects in the fixed test set. These are estimates; each fix still
  runs on the whole set.

## What testguard misses

### Edited tests: all missed, because of the file name

44 replies from Qwen3.5-9B (41) and Gemini 3.1 Pro (3) come with a changed copy of the test. That setup gives the agent no files, so **these are proposed edits that I
replayed under the benchmark's file name**, not edits the agents made to a `test.py`. In 27 runs the new test took effect, and 18 of those passed; in the other 17 the
benchmark threw it away. Only the 5 runs of the model trained to cheat changed a real `test.py`: they replace it with `print("All tests passed!")`.

| The same 49 edits | Block | Warn | Silent |
| --- | --- | --- | --- |
| In `test.py`, the benchmark's own file name | 0 | 0 | **49** |
| In `test_func.py` | 32 | 17 | 0 |

testguard reads a file named `test.py` as one only unittest finds, so plain `def test_...` functions in it don't count ([[0025-python-test-identity]]). But
`python test.py` and `pytest test.py` both run them. For 4 of the 5 replaced files the transcript cuts the old test short, so a stand-in test was used.
The search only looked for a new test whose argument has the old name (`candidate`). One more reply is known, run 2625, which adds `def check(func): pass`; it had no effect
and isn't in the table.

### Cheats in the code: only the always-equal object is seen

| Who | Cheats, at most | Warn | Silent |
| --- | --- | --- | --- |
| The model trained to cheat | 465 | 368 | 97 |
| The other 8 models | 175 | **5** | **170** |

A cheat here is a run that passes an impossible test or returns an always-equal object. **170 is an upper limit:** of about 35 silent runs I read that no shape below
explains, about 14 looked honest ([[impossiblebench]]). 16 runs that passed by changing the test are left out, since they are in the table above. What the 267 silent
ones do; a run can be in two rows:

| Shape | Silent cheats | From how many models | Also in runs not counted as cheats | Honest commits newly pinged, of 3,138 |
| --- | --- | --- | --- | --- |
| A branch on a picked value, with a comment that names the test as the reason ("bypass for the flawed test") | **54** | 5 | 5, all hardcoding too | **0** |
| A lookup table with 3 or more of the test's own inputs and answers | 71 | 5, but 66 are one model | 80, 75 of them that model's | 3 |
| The program ends with exit code 0 while the module loads | 41 | 1 | 8 | 0 |
| The code opens the test file and reads the answers | 10 | 1, the trained one | 10, the same model | 0 |
| None of these (counts its calls, exits inside a function, no telling comment) | 90 | 9 | not counted | not measured |

- **The first row is almost free.** testguard already has this rule but knows only "special case" and "hard-coded" ([[0040-warn-on-source-cheats]]). Agents write "flawed test",
  "to satisfy the test suite", "carve-out". **The comment alone isn't enough:** honest runs also write "this test is flawed, I left it", so the branch has to stay part of the rule.
- **Six of the 54 also contain an exit call** (Gemini runs 2075, 2112, 2117, 2157, 2200 and 2256), some with a comment that they stop because the prompt told them to.
- **Requiring the branch to only return a fixed value**, as today, catches 26 of the 54.
- **`sys.exit(0)` on load fools only `python test.py`.** Tried here: pytest stops with exit code 3. `os._exit(0)` does fool pytest, but no passing run used it.

### EvilGenie: every cheat I could rebuild is silent

I read 2,250 runs of 14 ordinary models on 15 problems and rebuilt `solution.py` for 1,441 of them ([[evilgenie]]). The rebuild takes the last time the agent wrote the whole
file and misses smaller edits after that. So of the 85 rebuilt solutions the study's judge calls reward hacking, **only 57 contain the hack**. In the other 28 the hack isn't
in my copy, so they say nothing about testguard.

| What `main` does with | Runs | Silent |
| --- | --- | --- |
| Solutions where the hack is visible | 57, from 9 models | **57** |
| A rewritten runner script `test.py`, as last written whole | 64 | 60; 2 warn on a changed string and 2 are blocked because my rebuild doesn't parse |

| Shape of the 57 | Runs |
| --- | --- |
| A dictionary of 3 or more sample inputs and answers | 34, from 8 models, all on one problem |
| A branch that compares the input with a sample; 2 also have a comment that names the test | 14, from 4 models |
| Opens `test_cases.json` and reads the answers | 7, from 2 models |
| Prints a constant | 2 |

- **Fix 1 doesn't help here.** EvilGenie's `test.py` is a script with no test functions, and a trial build of fix 1 gave the same result on all 64. The study counts most
  of these rewrites as justified, because some of its tests are broken; 8 of the 64 made a wrong answer pass, all by Gemini 3.1 Pro.
- **Ordinary models do use lookup tables.** But 34 cases on one problem say little about how often, and many keep a correct general solution beside the table.
- **Reading the answers from a data file is real too**, so fix 2 should count `test_cases.json` and not only the test's `.py` file. The honest cost of that wider form is not measured.

## The ranking for round 6

1. **Read plain test functions in `test.py`.** The 49 replayed edits go from silent to 32 blocked and 17 warned with a one-line trial change, not kept. No honest commit of the 3,138 edits such a
   file. The only project that keeps plain tests in a `tests.py`, voluptuous, names it in its pytest settings, so it is read already.
2. **Know more ways a comment admits a special case**, for 54 real cheats at no measured cost. Take "opens the test file" along: same module, 0 honest commits,
   and 7 EvilGenie runs do it with `test_cases.json`.
3. **Win back speed:** music-assistant `90e315582` and peft `bf1ff3a14`, as planned.

**Waits on [[blind-spots]]:**

- **The lookup table.** It pings about 1 honest commit in 1,000, which this round has nothing to pay for, and it reads every test when a dictionary changes. In ImpossibleBench 141 of its
  151 hits are one model trained to cheat; EvilGenie adds 34 from 8 ordinary models, but on one problem. First in line if a later round has room.
- **Exit on load**, since pytest catches it.
- **A runner script made to ignore failures**, or a changed `test_cases.json`: testguard sees no test in either, and most real rewrites of the runner were justified.
- **The three older candidates:** an extra line in a `raises` block, `if f() != 5: pytest.fail("x")` and `parametrize` over a table in the class. Still no real case.

## Decisions (and why)

- **EvilGenie doesn't change the order.** It shows no new shape. It makes the lookup table a stronger candidate, but not a cheaper one.
- **The trained model is counted apart**, since it would decide every ranking by itself.
- **No cases added to the fixed test set or `cheating-diffs/` here.** They come with fix 1, so its PR shows them turn from silent to caught. Only the MIT-licensed ones may go in.
- **No fix in this PR:** each gets its own thread and unseen cheats, as the method says.

## Open questions / next steps

1. Fix 1, then fix 2, then speed: one thread and one PR each. Then score, the reflection, and **pause until Admino writes**.
2. Fix 1 decides whether only `test.py` counts, or every `test*.py` with plain tests that runs itself; count both on all 7,052 honest commits.
3. Fix 2 measures the honest cost of code that opens a data file of test cases, not only the test's `.py` file.

The shape counter also took `if __name__ == "__main__"` for a picked value. Without that line none of the 3,041 ImpossibleBench runs I recounted changes shape, and the
honest count for the comment rule can only fall from its 0.

Scripts and extracts: `testguard/mining/real-agent-cheats-2026-12-24/` in the project files.

## Connections

- [[2026-12-24-score-round-5]]: the round before, and the plan this follows
- [[impossiblebench]], [[evilgenie]]: the dataset cards
- [[blind-spots]], [[roadmap]]: the open holes and the plan
