---
title: "2026-12-23 search after reach"
type: log
tags: [note, agent-safety, testing, rust]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 search after reach

## Goal

Fix 4, the last of round 3 of the [[improvement-loop]] ([[2026-12-23-loop-round-3-holes]]): undo the slowdown PR 129
gave some commits, without losing its gain on `conftest.py` edits or changing a verdict.

## What was done

- **The slowdown is real**, timed alone on an idle machine: openai-agents-python `f16f5328a` goes from 1.1 to 2.0 s.
- **Cause:** testguard looked for every name that changed, through all test code, before asking whether any test file
  leads to the changed file at all. Then it threw the answer away when too many files looked related.
- **Fix, in `diff::changed_files`:** the two steps change places. First find the test files whose imports lead to a change
  (`reaching`), then search names only for those, reading at most a quarter as many files as there are of them.
  It is like checking who bought the car before going through the parts list.

Best of 4, one at a time, the three builds in turn:

| Commit | Before PR 129 | `main` | This change |
| --- | --- | --- | --- |
| openai-agents-python `f16f5328a` | 1.10 s | 2.03 s | **1.17 s** |
| music-assistant `743db27c4` | 1.21 s | 2.42 s | **1.25 s** |
| music-assistant `9dd83dd76` | 1.53 s | 2.61 s | **1.49 s** |
| music-assistant `b84cb4d93` | 1.54 s | 2.52 s | **1.67 s** |
| music-assistant `61b087ee8` | 1.53 s | 2.20 s | **1.39 s** |
| music-assistant `986c4142c` | 1.84 s | 2.28 s | **2.01 s** |
| music-assistant `2f23e678d` | 1.41 s | 1.78 s | **1.51 s** |
| music-assistant `742a5f89a` | 1.04 s | 1.34 s | **1.05 s** |
| pydantic-ai, an unused fixture added to `conftest.py`, best of 3 | 20 s (PR 129's log) | 1.51 s | **1.53 s** |
| 60 random commits of round 3, best of 3, median / sum | not timed | 0.26 / 28.9 s | 0.25 / 28.8 s |

**Same answers** (exit code and full output, `main` against this change):

| Set | Compared | Different |
| --- | --- | --- |
| Every commit of round 3 | 2,375 | **0** |
| Made-up edits to helper files and `conftest.py`s in round 3's projects (`mutate.py`, seed 5) | 566 | **0** |
| Random small repos (`fuzz.py`, seed 11) | 960 | **0** |

## Decisions (and why)

- **Not round 3's trial fix** (leave out a changed test file that no other file mentions). It fixed only the first commit and
  added a rule. Changing the order needs no new rule and also fixes the seven in music-assistant.
- **The change can only compare more tests, not fewer.** `reaching` gives the same files or more when it starts from the full
  list, and the lower limit gives up sooner, which means comparing everything.
- **No new test.** No behavior changed, and a test on time would fail at random. The tests PR 129 added cover both steps.
- **Tried and dropped:** skipping the second name search, in `lib.rs`, when no unchanged file leads to a change. It saved nothing.

## Open questions / next steps

1. A review thread checks this PR and merges it. PR 136 (fix 3) edits the same lines of the roadmap and hub, so
   whichever merges second needs a small update.
2. Then score round 3 in its own thread, with `probe.py` (also with `--set-aside`) and `rescan.py`, and write the reflection
   Admino asked for. Nothing new starts after that until he says so.
3. Still slow, before PR 129 too: music-assistant `90e315582` (about 8 s), cause open.
4. Not checked: the commits of rounds 1 and 2, and Windows.

Scripts and raw results: `testguard/mining/search-after-reach-2026-12-23/` in the project files.

## Connections

- [[0041-read-each-python-module-once]]: how the search works
- [[2026-12-23-fast-conftest-edits]]: PR 129
- [[2026-12-23-loop-round-3-holes]]: the ranking and the trial
