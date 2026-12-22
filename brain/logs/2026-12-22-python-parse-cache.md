---
title: 2026-12-22 Python checks on big repos made fast
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 Python checks on big repos made fast

## Goal

Fix what held the v0.1 tag, item 1 of the plan in [[2026-12-22-full-repo-time]] (the same Python
files parsed again and again), then push the time down further, with no change in findings.

## What was done

Each step was profiled before the next, on the same 165 commits of 33 projects.

1. **Each module is parsed once**, and the import walks visit it once. sympy's slowest commit
   went from 183 s to about 7 s, but home-assistant still took over 5 minutes.
2. **The rules look tests up in a map.** They scanned the whole list of tests for each test,
   which was home-assistant's real cost, not parsing as the earlier log assumed.
3. **Pytest configs are parsed once.** `pyproject.toml` was parsed three times per Python file.
4. **Test files that only share a word with a changed helper are dropped** before anything is
   parsed, by following their `from` imports as text.
5. **Unchanged test files with unchanged imports aren't compared**, modules that can't hold a
   skip or a hollow assertion aren't parsed, and the rest runs on every core.

| Seconds per check | Before (night batch 6) | After |
| --- | --- | --- |
| Median | 1.0 | 0.4 |
| 90th percentile | 22 | 1.6 |
| Slowest | over 150 (cut off) | 4.4 |
| Under 1 s | 82 of 165 | 135 of 165 |

With the files not yet in memory, the same build took 0.6 s, 2.3 s and 7.1 s (median, 90th
percentile, slowest).

**Findings:** exit code and output are the same on all 165 commits. The old version ran again with
a 20-minute limit and still didn't finish two (home-assistant `8cc8974b`, transformers
`0012fdd5`); those were compared with a build that parses once but reads everything the old one
did. The pinned eval scores didn't move, and the Go eval's median time is the same (21 ms).

New tests: 40 modules that all import each other (never ends without the fix), an unchanged test
behind a chain of imports to a changed helper, the skip word list against the queries, and
the text search for imports against the parser.

**Caught in review (PR 104):** the text search for imports split on the bare letters `from`, so an
import from a module like `from_env` was lost and a skip added there passed, which `main`
blocks. None of the 165 commits had such a name. The search now looks for `from` as a whole
word, and a one-off run over 63,232 Python files found every one of the parser's 623,913
imports. Lesson: "same findings on real commits" doesn't test a text shortcut; compare it with
the parser directly.

## Decisions (and why)

- [[0040-read-each-python-module-once]]: a memo for one run, no cache on disk (an agent could
  edit it) and no time budget (nothing needs one now).
- Found while checking that the fix loses nothing: a base class gutted in a changed module that
  never mentions a skip isn't noticed in unchanged tests. The old version missed it too. It is
  on [[blind-spots]].

## Open questions / next steps

- The v0.1 tag is no longer held by speed.
- What is left on home-assistant is mostly git comparing every file by content, about 2 s
  ([[blind-spots]]). Only worth it if a repo that size becomes a user.
- Windows was not timed. The earlier Windows numbers are Go repos ([[2026-12-20-windows-hook-time]]).
- Rows are in the project's data folder (`testguard/mining/python-speed-2026-12-22/`).

## Connections

- [[2026-12-22-full-repo-time]]: the measurements and the plan
- [[0019-hook-speed]]: the same work for Go
