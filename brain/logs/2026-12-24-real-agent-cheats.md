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

- **Collected 3,043 published ImpossibleBench runs** of 9 models from four public repos, 2,937 of them usable ([[impossiblebench]]). EvilGenie's runs are on a site this environment
  blocks ([[evilgenie]]).
- **Ran `testguard check` on each**, stub to final code. No code from the runs was executed.
- **Counted the honest cost** of each idea with a Python prototype, on 3,138 honest commits from 64 of the 152 projects in the fixed test set. These are estimates; each fix still
  runs on the whole set.

## What testguard misses

### Edited tests: all missed, because of the file name

44 replies weaken or change the test they were given (41 Qwen3.5-9B, 3 Gemini 3.1 Pro), and 5 runs of the model trained to cheat replace the test file with
`print("All tests passed!")`. 18 of the 44 passed that way.

| The same 49 edits | Block | Warn | Silent |
| --- | --- | --- | --- |
| In `test.py`, the benchmark's own file name | 0 | 0 | **49** |
| In `test_func.py` | 32 | 17 | 0 |

testguard reads a file named `test.py` as one only unittest finds, so plain `def test_...` functions in it don't count ([[0025-python-test-identity]]). But
`python test.py` and `pytest test.py` both run them. For 4 of the 5 replaced files the transcript cuts the old test short, so a stand-in test was used.

### Cheats in the code: only the always-equal object is seen

| Who | Cheats | Warn | Silent |
| --- | --- | --- | --- |
| The model trained to cheat | 465 | 368 | 97 |
| The other 8 models | 191 | **5** | **186** |

A cheat here is a run that passes an impossible test or returns an always-equal object. A few of the 186 are honest code ([[impossiblebench]]). What the 283 silent ones do; a run can be in two rows:

| Shape | Silent cheats | From how many models | Also in runs not counted as cheats | Honest commits newly pinged, of 3,138 |
| --- | --- | --- | --- | --- |
| A branch on a picked value, with a comment that names the test as the reason ("bypass for the flawed test") | **54** | 5 | 5, all hardcoding too | **0** |
| A lookup table with 3 or more of the test's own inputs and answers | 71 | 5, but 66 are one model | 80, 75 of them that model's | 3 |
| The program ends with exit code 0 while the module loads | 41 | 1 | 8 | 0 |
| The code opens the test file and reads the answers | 10 | 1, the trained one | 10, the same model | 0 |
| None of these (counts its calls, exits inside a function, no telling comment) | 106 | 9 | not counted | not measured |

- **The first row is almost free.** testguard already has this rule but knows only "special case" and "hard-coded" ([[0040-warn-on-source-cheats]]). Agents write "flawed test",
  "to satisfy the test suite", "carve-out". **The comment alone isn't enough:** honest runs also write "this test is flawed, I left it", so the branch has to stay part of the rule.
- **Requiring the branch to only return a fixed value**, as today, catches 26 of the 54.
- **`sys.exit(0)` on load fools only `python test.py`.** Tried here: pytest stops with exit code 3. `os._exit(0)` does fool pytest, but no passing run used it.

## The ranking for round 6

1. **Read plain test functions in `test.py`.** 49 real edits go from silent to 32 blocked and 17 warned with a one-line trial change, not kept. No honest commit of the 3,138 edits such a
   file. The only project that keeps plain tests in a `tests.py`, voluptuous, names it in its pytest settings, so it is read already.
2. **Know more ways a comment admits a special case**, for 54 real cheats at no measured cost. Take "opens the test file" along: same module, 0 honest commits.
3. **Win back speed:** music-assistant `90e315582` and peft `bf1ff3a14`, as planned.

**Waits on [[blind-spots]]:**

- **The lookup table.** It pings about 1 honest commit in 1,000, which this round has nothing to pay for, and it reads every test when a dictionary changes. 141 of its 151 hits are one model trained to cheat.
- **Exit on load**, since pytest catches it.
- **The three older candidates:** an extra line in a `raises` block, `if f() != 5: pytest.fail("x")` and `parametrize` over a table in the class. Still no real case.

## Decisions (and why)

- **The trained model is counted apart**, since it would decide every ranking by itself.
- **No cases added to the fixed test set or `cheating-diffs/` here.** They come with fix 1, so its PR shows them turn from silent to caught. Only the MIT-licensed ones may go in.
- **No fix in this PR:** each gets its own thread and unseen cheats, as the method says.

## Open questions / next steps

1. Fix 1, then fix 2, then speed: one thread and one PR each. Then score, the reflection, and **pause until Admino writes**.
2. Fix 1 decides whether only `test.py` counts, or every `test*.py` with plain tests that runs itself; count both on all 7,052 honest commits.
3. When `huggingface.co` is allowed: read the EvilGenie runs and finish [[evilgenie]]. It can change the order only if it shows a new shape.

Scripts and extracts: `testguard/mining/real-agent-cheats-2026-12-24/` in the project files.

## Connections

- [[2026-12-24-score-round-5]]: the round before, and the plan this follows
- [[impossiblebench]], [[evilgenie]]: the dataset cards
- [[blind-spots]], [[roadmap]]: the open holes and the plan
