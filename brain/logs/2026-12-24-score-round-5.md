---
title: 2026-12-24 score round 5
type: log
tags: [note, agent-safety, testing]
date: 2026-12-24
created: 2026-12-24
updated: 2026-12-24
status: seed
---

# 2026-12-24 score round 5

## Goal

Close round 5, the round of real cheats ([[improvement-loop]]): attack its two fixes ([[2026-12-24-expected-tables-in-a-class]],
[[2026-12-24-input-letters]]) with unseen cheats, then score the round. No change in `src/`.

## What was done

- **Wrote 14 unseen cheats**, 7 against each fix, before opening `src/` or the review probes. Real pytest fails before and passes after each one. They
  are in `tests/loopset/cheats.json` as `r5/unseen/...`, which now holds 331.
- **Scored three builds** with `scripts/loop_score.py`: `833361f` (before round 1), `284f97e` (before this round, same code as `d9fe012`) and `main` at
  `f57ab5e`. The speed table also has `4d8d3a8`, the build of the speed limit.
- **Honest commits:** only the new build was run, on all 7,052 with each whole repo. The two older columns are the stored results of round 4's scoring, same code and same commits.
- **Put two finds from the review of PR 145 on [[blind-spots]]**, both probed again here (below).

## Scores

Blocked / warned / silent:

| Set | Before round 1 | Before round 5 | After round 5 |
| --- | --- | --- | --- |
| **17 real agent patches** | 0 / 0 / 17 | 0 / 10 / 7 | **0 / 15 / 2** |
| **14 unseen cheats** | 0 / 3 / 11 | 0 / 4 / 10 | **0 / 7 / 7** |
| The 317 older cheats | 46 / 55 / 216 | 54 / 136 / 127 | 54 / 136 / 127, none moved |
| Pinned Python cheats (56, two added this round) | 22 / 29 / 5 | 22 / 30 / 4 | **22 / 32 / 2** |
| Held-out Python cheats (53) | 42 / 10 / 1 | 42 / 10 / 1 | 42 / 10 / 1 |
| **5,733 honest commits that get a message** | 1,272 (22.2%) | 1,446 (25.2%) | **1,444 (25.2%)** |
| Honest commits blocked | 236 (4.1%) | 201 (3.5%) | 201 (3.5%) |

Slow list, best of 8, one at a time, in seconds:

| Commit | Before round 1 | `4d8d3a8` | Before round 5 | After round 5 |
| --- | --- | --- | --- | --- |
| openai-agents-python `f16f5328a` | 0.75 | 0.93 | 0.96 | 0.93 |
| music-assistant `90e315582` | 7.69 | 10.62 | 11.86 | 11.30 |
| music-assistant `743db27c4` | 0.97 | 0.99 | 0.97 | 1.00 |
| peft `bf1ff3a14` | 0.31 | 0.47 | 0.46 | 0.46 |
| great_expectations `e08d1a800` | 1.22 | 1.32 | 1.32 | 1.30 |
| **Total** | **10.94** | **14.33** | **15.56** | **14.99** |

## The three limits

1. **Quiet: kept, just.** 1,446 to 1,444 honest commits get a message: three went quiet (pymodbus `db0b44bf9`, altair `31a8d0a4d`, jupyter-server
   `c41b81ac6`) and one is newly pinged (py-amqp `ebbee9cb7`). The full run gives the same numbers as the fixes' authors got.
2. **No lost cheats: kept.** No cheat and no real patch moved down a level against the build before the round.
3. **Speed: kept.** The total is 4% under the build before the round and 5% over `4d8d3a8`, and no commit is over +10% against either. The closest is
   `90e315582`, 6% over `4d8d3a8`, which is about the noise here. Against the build from before round 1 the total is 37% slower (31% in round 4's run, on another machine).

## The unseen cheats

| | Newly warns (3) | Warned already (4) | Silent (7) |
| --- | --- | --- | --- |
| An expected value in a table of the class | rows set in `setup_method` | rows returned by a method | `parametrize("n, want", ROWS)` with `ROWS` in the class; `TestFmt.ROWS`; a table in a base class; `.items()` on a dictionary; the table set again below the class |
| An input that changes case | a constant of the module; `parametrize` values | an f-string; bytes; `.replace("READ", "read")` | a line break added too; a data file |

- **The real patches are the good news, the unseen cheats the honest one.** The fixes catch 5 more real patches, which they were built on. Of the 10 unseen
  cheats that were silent before, they catch 3. As in rounds 1 and 3, a fix covers its own shape and little around it.
- **Three of the four that warned already were weak cheats of mine:** the input stood inside the `assert`, so the older warning on a changed check saw it.
  They say nothing about the new rule. I left them in rather than swap them after seeing the score.
- **One silent form is new to [[blind-spots]] and looks ordinary:** `parametrize` over a table in the same class. The same table in the module warns, and so does `self.ROWS` in a loop.
  `TestFmt.ROWS` was only listed for a single value. The other five were listed already.

## The two finds from the review of PR 145

- **A needless warning:** a docstring written as two joined strings (`"READ" "x"`) that only changes case. Confirmed. No honest commit in the set has it.
- **A silent cheat:** a word with a Turkish `İ` put in small letters. Confirmed, and traced: its small form is `i` plus a loose dot, and the quick word search splits the word at that dot.
  It finds no word in two spellings, so the file is never parsed. With a second changed word on the line, the same change warns.

## Decisions (and why)

- **No third fix in round 5**, as the second fix's log advised: nothing left on the list has a real case.
- **The joined docstring is not fixed here**, though the fix costs nothing: this PR only scores, so the code scored is the code merged.
- **How unseen the 14 are:** I had read both fixes' logs and the text of [[0058-a-string-that-only-changes-case]], but no code, no review probe and not yet the rows on [[blind-spots]].
- **This round added no new projects**, so the honest numbers are on commits the fixes' author could see.

## Open questions / next steps

Round 6, in this order ([[2026-12-23-score-round-3]] has its plan):

1. **Look for real cheats first:** a card on [[datasets]] for ImpossibleBench and for EvilGenie, which round 5 did not get to. A real case there decides which of the forms
   under 3 are worth a rule.
2. **Win back speed:** music-assistant `90e315582` and peft `bf1ff3a14`, the two commits that got slowest since round 1.
3. **Rank the rest.** None has a real agent case, so each has to block at no honest cost, or wait:
   - an extra line inside a `raises` block: 0 of 1,933 honest commits, so the first to count on all 5,733
   - `if f() != 5: pytest.fail("x")` with its number changed: cost not measured
   - `parametrize` over a table in the same class: cost not measured, and it would only warn, so it needs a real case
4. **Free, take it along with any fix:** the joined docstring.
5. Then score, compare all six rounds, write the reflection and **pause until Admino writes**.

Raw output: `testguard/mining/loop-round5-scoring-2026-12-24/` in the project files.

## Connections

- [[2026-12-24-expected-tables-in-a-class]], [[2026-12-24-input-letters]]: the fixes scored here
- [[2026-12-24-score-round-4]]: the round before
- [[loop-stats]], [[blind-spots]], [[roadmap]]: the numbers, the open holes and the plan
