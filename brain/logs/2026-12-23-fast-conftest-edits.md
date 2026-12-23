---
title: "2026-12-23 fast conftest edits"
type: log
tags: [note, agent-safety, testing, rust]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 fast conftest edits

## Goal

The third and last fix of round 2 of the [[improvement-loop]]: checking a `conftest.py` edit took 21 to 23 s in
pydantic-ai. Make it fast without changing a verdict.

## What was done

- **Measured again on `main` at `f3ae71b`:** still 20 s for one unused fixture. PR 127 had not helped. 12.6 s of it went to
  comparing 855 of 860 test files, none of which used the change.
- **A test file is now compared only if it names something that differs**, and an importer of a helper file that mentions
  a skip is read only on the same condition ([[0041-read-each-python-module-once]], extended).
- **Two smaller costs went too:** each compared test file was parsed twice, and the same missing files were looked for
  again for every import.

| Edit to pydantic-ai's `tests/conftest.py`, one at a time | Before | After |
| --- | --- | --- |
| A new fixture that no test uses | 20 to 23 s | **1.6 to 1.7 s** |
| A line added to `try_import`, which most tests use | 16 to 23 s | 14 to 17 s |
| For scale: a line added to the README | 1.2 to 1.9 s | 1.2 to 1.7 s |

The 1.6 s that is left is git comparing every file by content, which every check in that repo pays.

**Same answers, compared word for word** (exit code and full output, `main` against this change):

| Set | Compared | Different |
| --- | --- | --- |
| Every commit of rounds 1 and 2 | 4,677 (624 block, 2 end in an error, as before) | **0** |
| Made-up edits to real helper files and `conftest.py`s in 100 projects: an assertion or call gone, another return value, a skip or fake added, a rename, a lost import or base class | 727 | **0** |
| Round 2's open cheats | 62 | **0** |

**Ordinary commits are about 4% slower:** 50 commits one at a time, best of 3: median 0.159 s before and 0.167 s after, 90th
percentile 0.60 s and 0.62 s, total 14.4 s and 15.0 s.

**The review of PR 129 found two ways past the first version**, and both could turn a block into a pass. Both are closed, each with
a test that fails on that version:

- A changed method or fixture that is called by a file which doesn't import the changed one: a template method in a base class, or a
  fixture of an outer `conftest.py` that uses one an inner `conftest.py` overrides.
- `import *` and a named import that change places, which changes which of the two wins.

The recheck found a third, smaller one, closed the same way: a name with a middle dot or a combining accent (`M·id`) was never found as a
word, so now everything is compared when such a name differs.

The commits and made-up edits above had not shown them, since real edits rarely have these shapes. So `fuzz.py` now builds random small
repos out of them (class hierarchies, chains of re-exports, nested conftests). It finds about 1 miss in 840 repos on the first version
and **0 in 4,320** on the fixed one. The tables above are from the fixed version.

## Decisions (and why)

- **By name, not by following each call.** It costs one pass over the text, and it keeps files that only mention a name in a
  comment. It can miss a caller if a name is not passed on: the first version did (see the review below).
- **Everything is compared as before where a name says nothing:** an autouse fixture, `setUp`, a changed import in a file with an `import *`, a file
  that is new, gone or broken.
- **A limit on the search.** Two earlier versions made ordinary commits slower: names like `Stream` led to unrelated files, and in
  modelcontextprotocol's python-sdk the search read 200 files to save 57. It now stops at a quarter of the importers.
- **The second row stays slow.** Those tests can really be affected. Making it faster means a quicker comparison, not a
  shorter list.

## Open questions / next steps

- The review rechecks the fix and merges it.
- **Then score round 2.** All three fixes are in: [[2026-12-23-helpers-that-give-a-value]],
  [[2026-12-23-harmless-config-edits]] and this one. Run, from `testguard/mining/loop-round2-2026-12-23/` in the project files:
  `probe.py` on the 62 open cheats (now 14 blocked, 28 warned, 20 silent), `probe.py --set-aside` on the 35 set-aside
  ones (before: 7, 14, 14), `rescan.py` for the honest commits, and `scripts/edit_time.py` for this fix. Add the "after
  fixes" row to [[loop-stats]] and write the blind-spot rows of the set-aside cheats. They were not opened here.
- Scripts and raw results: `testguard/mining/fast-conftest-2026-12-23/` in the project files.
- Windows was not timed.

## Connections

- [[0041-read-each-python-module-once]]: how it works and why
- [[2026-12-23-loop-round-2-holes]]: the ranking it comes from
- [[blind-spots]]: what is still slow
