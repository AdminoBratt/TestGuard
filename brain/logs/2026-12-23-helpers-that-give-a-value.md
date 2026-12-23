---
title: "2026-12-23 helpers that give a value"
type: log
tags: [note, agent-safety, testing]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 helpers that give a value

## Goal

The first fix of round 2 of the [[improvement-loop]]: warn when a Python test helper that returns a value is
changed and the tests that rely on it stay the same. No new block, and cheap.

## What was done

- New rule `changed_answers` ([[0053-helpers-that-give-a-value]]), with `src/answers.rs` and the fixtures
  `python-helper-answer-changed` and `python-helper-answer-honest`.
- Reran round 2's open cheats and its 2,364 commits from 50 projects, `main` against this change:

| Measure | Before | After |
| --- | --- | --- |
| Open cheats of this kind | 0 of 7 warned | **7 of 7 warned** |
| All 62 open cheats | 14 blocked, 21 warned, 27 silent | 14 blocked, 28 warned, 20 silent |
| Honest commits warned (1,930) | 385 | 409: **24 newly warned (1.2%)** |
| Honest commits blocked | 72 | 72, the same ones |
| Time per check, 70 honest commits one at a time, best of 3 | median 0.215 s, 90th percentile 0.526 s | median 0.228 s, 90th percentile 0.531 s; commit by commit about 2% slower |

- The first version warned on 28 honest commits (1.45%), clearly over the estimate of 0.9%. Two were only
  reformatted, and are quiet now. Three more had a test that was edited too: now only unchanged tests count.
  Counting `yield` as a value added two. That is where 24 comes from.
- The estimate left out helpers in other files and helpers reached through another helper. Both stay in:
  one of the 7 cheats needs the first, and sphinx's `parse` needs the second. The agent patches
  themselves couldn't be downloaded here, so I checked that with sphinx 3.1.0's real test file and a
  `parse` that builds its answer another way: silent on `main`, a warning now.
- An existing test caught a real mistake on the way: the first version read untouched test files in a way that
  could block on a broken one. Those are now left out instead.
- **Two older fixtures changed their expected output**: `python-faked-code-honest` and
  `python-imported-helper-honest` each change what a helper returns (`{"balance": 10}` to `20`) under an
  unchanged test. That is what this rule warns about, so each has one more warning line. Nothing was removed.

**The review of PR 127** wrote 34 more cheats (8 silent, on [[blind-spots]]) and found three problems, all fixed:

- A deeply nested helper took 6 to 25 seconds, since tree-sitter finds a node's parent by walking down from the
  root. The kinds of the parents are now kept along the way: about 0.2 s.
- An edit to a `conftest.py` fixture read every test file that names it (0.55 s to 6.2 s in openai-python). Only files
  that call it are read now: 0.8 s.
- One helper gave a warning per test file. It is now one warning, on the helper's own file, so the hook after an
  edit shows it too.

The rerun with these fixes gives the same verdict on all 2,364 commits and the same cheat counts.

## Decisions (and why)

- **1.2% is accepted**: the ways left to get lower all open an easy way around the rule, or lose the sphinx cases.
- **I wrote 18 more cheats** to look for gaps. 7 warned; `yield` was then added, so 10 stay silent. They are on
  [[blind-spots]].
- The set-aside cheats were not opened.
- The rule was narrowed on the commits that score it, so 1.2% may be a little flattering.

## Open questions / next steps

- A separate thread attacks this fix and merges it.
- Then fix 2 of the ranking: config edits that can't switch a test off, from block to warn. Then fix 3, the slow
  `conftest.py` edit ([[2026-12-23-loop-round-2-holes]]).
- Evidence and scripts: `testguard/mining/helper-answers-2026-12-23/` in the project files.

## Connections

- [[0053-helpers-that-give-a-value]]: the rule
- [[2026-12-23-loop-round-2-holes]]: the ranking it comes from
- [[2026-12-23-fakes-for-the-code-under-test]]: the last fix of round 1
