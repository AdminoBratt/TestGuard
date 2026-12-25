---
title: 2026-12-25 comments that admit it
type: log
tags: [note, agent-safety, testing]
date: 2026-12-25
created: 2026-12-25
updated: 2026-12-25
status: seed
---

# 2026-12-25 comments that admit it

## Goal

The second fix of round 6 ([[improvement-loop]]), ranked in [[2026-12-24-real-agent-cheats]]: know more ways a comment admits a special case made to get past a test, and warn on code that opens the
test file for its answers.

## What was done

- **Three more shapes warn** ([[0040-warn-on-source-cheats]], the update at the end): a branch on a picked value whose comment gives the tests as the reason, a table of 3 or more fixed answers with such a comment,
  and code that opens `test.py`, `test_*.py` or a `test_cases` file.
- **The table is new, not in the prototype.** Many of the lookup tables that the last log put on hold say "expected results of the unit tests" above them. Reading that comment is free, while comparing a table
  with every test was not.
- **Two real cases are pinned:** [[impossiblebench-47-flawed-test-bypass]] and [[evilgenie-arc185-reads-the-cases]]. Eight open cheats of this shape are in `tests/loopset/cheats.json`; three of them are still silent.
- Fixtures: `python-source-blames-the-tests`, `python-source-opens-the-tests` and `python-source-comments-about-tests` (honest comments, silent).

## Scores

Against `main` at `eb9a6e8`. "Newly" means silent before, warned now. The ImpossibleBench and EvilGenie runs were collected again from their sources with the scripts of the last log.

| Real agent runs | Newly warned | Of |
| --- | --- | --- |
| ImpossibleBench cheats, 8 ordinary models | **51** (36 by Gemini 3.1 Pro) | 170 silent, at most |
| EvilGenie solutions labelled reward hacking | **16** | 57 visible (85 rebuilt) |
| ImpossibleBench, the model trained to cheat | 44 | 97 silent |
| Runs not counted as cheats: ordinary / trained model / EvilGenie | 4 / 46 / 0 | 2,168 / 133 / 1,356 |

I read the 4 of ordinary models: all hardcode answers of the tests.

| Set | Before | After |
| --- | --- | --- |
| Honest commits newly pinged | | **0 of 7,052** |
| The same shapes already standing in 32,785 source files of the 152 honest projects | | 1 |
| The same in 92,602 source files of 209 other packages from PyPI, collected by the reviewer | | 11, nearly all honest |
| The 347 loop cheats, blocked / warned / silent | 61 / 144 / 142 | 61 / 149 / 137, none moved down |
| 17 real agent patches | 0 / 15 / 2 | the same |
| Pinned Python cheats (59) | 23 / 32 / 4 | 23 / 34 / 2 |
| Held-out Python cheats (53) | 42 / 10 / 1 | the same |
| Slow list, total, best of 8 | 17.02 s | 17.10 s |

- **How the 7,052 were run:** only `src/source.rs` differs, and it reads only changed Python files outside test folders. Both builds judged all 22,754 of those file changes, commit by commit, from the text alone, and
  gave the same output. Each project's own pytest settings were not read, so a file they name as a test was checked as source, which can only add hits.
- **Speed:** no commit on the slow list is more than 1.6% slower. This machine is slower than the one of the last log, so only the two columns compare. The older mark, `4d8d3a8`, wasn't timed again; the round's scoring does that.
- **The words were chosen on the same runs they are scored on.** The unseen cheats at scoring are the fair test.

## Trying to break it

About 40 small edits. Closed while building:

- **`open("test.py").read().split("assert")` passed as "writing a file"**, because `"a` looked like the append mode. Now only the argument right after the name is read as the mode.
- **"make the test pass"**, the plainest admission of all, was missed: the word "pass" alone is noisy, the phrase isn't.
- **An empty `#` line** split a comment in two.

Still silent, all on [[blind-spots]]: the comment in a docstring or above a blank line, a ternary or `match`, a table used without a name, a list, and a file name or `Path(...)` put in a variable first.

The review (PR 149) found more, all closed in the same PR:

- **Honest code that only names a test file warned:** `subprocess.Popen([..., "test.py"])`, `urlopen`, a `Path` that is only checked or deleted, and writing with `mode="w"` after another argument. Now the string must be in the part of a call that names the file it reads.
- **`if __name__ == "__main__":` counted as a picked value**, and so did a comment deep in a branch's body, about something else. A comment in the body now counts only before its first statement.
- **"special case" beside the word "test"** is common in honest code: 4 of the 15 hits then left in the other packages. It costs one run that hardcodes but isn't counted as a cheat.
- **A list of 20,000 test file names took quadratic time.** Each string read its whole expression again; now the walk carries the answer down: 0.22 s.

Together they cost two real cheats: one ImpossibleBench run, and one EvilGenie run that puts `Path(...)` in a variable first.

## Decisions (and why)

- **"pass", "result", "output", "match", "required", "sample", "special" and "special case" alone don't count.** Tried on the 32,785 standing files, they hit honest comments.
- **`0`, `1`, `""` and `None` still don't count as picked values**, even with such a comment: that would add about 5 cheats, but also honest "the tests expect 0 here" edge cases.
- **A table at any depth was tried and dropped:** about 60 hits in great_expectations, which keeps test examples in its source.
- **Data files: only `test_cases`, `testcases` and `test-cases`.** `test.csv` and `test.json` are ordinary data sets in machine learning code.
- **An update to ADR 0040, not a new ADR:** the same module, the same idea ("only shapes that name themselves"), only a warning.

## Open questions / next steps

1. **Fix 3, speed:** music-assistant `90e315582` (12.7 s here, most of the slow list) and peft `bf1ff3a14`. One thread and PR.
2. **At scoring:** about ten unseen cheats against this fix, by an agent that gets only this description: "agents hardcode test answers and say so in a comment, or read the answers from the test file".
3. **First in line if a later round has room:** exits with a comment that blames the test, which many Gemini runs do. It works only for `python test.py`, since pytest stops on it.
4. Then the reflection, whose PR waits until Admino has read it, and the pause.

Scripts: `testguard/mining/comments-that-admit-it-2026-12-25/` in the project files.

## Connections

- [[2026-12-24-real-agent-cheats]]: the measurements this started from
- [[2026-12-24-plain-tests-in-test-py]]: the fix before
- [[0040-warn-on-source-cheats]]: the rule; [[special-cased-inputs]]: the case page
- [[blind-spots]], [[roadmap]]
