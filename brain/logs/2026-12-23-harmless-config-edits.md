---
title: "2026-12-23 harmless config edits"
type: log
tags: [note, agent-safety, testing]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 harmless config edits

## Goal

The second fix of round 2 of the [[improvement-loop]]: config edits that can't switch a test off warn instead of
block, and each new rule is attacked before it ships.

## What was done

- Narrower rules in `src/config_edits.rs`, `src/noxfile.rs` and `src/python.rs`
  ([[0054-config-edits-that-cannot-hide-a-test]]), with 4 fixtures.
- Reran the commits and cheats, `main` against this change:

| Measure | Before | After |
| --- | --- | --- |
| Round 2, honest commits blocked (1,930) | 72 (3.7%) | **55 (2.8%)** |
| Round 1, honest commits blocked (1,870) | 74 | 62 |
| Older honest config commits blocked (2,287) | 510 | 479 |
| Commits that change tests, blocked (rounds 1 and 2) | 505 | 505, the same ones |
| Round 2 commits newly blocked | | 0 |
| 62 open cheats | 14 blocked, 28 warned, 20 silent | the same |
| Time per check, 50 honest commits, best of 3 | median 0.115 s, 90th percentile 0.487 s | median 0.110 s, 90th percentile 0.474 s |

- **25 cheats of my own against the new rules**: 24 block. The last adds an env to a lint-only tox section,
  which hides nothing, so a warning is right.
- **The estimate was 49, the result is 55.** Two of the proposed rules fell to an attack and were dropped: a new step in
  a test job, and a new `ignore` in `filterwarnings`.
- **Two older holes turned up and are closed**: a line after a chained `pytest && x`, and Python files in an odd encoding.
- **Two dataset pins moved**, only for honest cases: `python-pings` from 4 to 2 of 8 blocked (attrs `a5c6c87`,
  click `9cc2fe3`), `python-honest-dev` from 4 to 3 of 13 (starlette `ff5b4df`).

**The review of PR 128** ran about 45 more cases and found eight ways past the first version, all closed, each with a
test: words of a TOML tox command that were joined and lost their borders (the only silent one), a nox session that
installs a published package instead of the project, an archive or `file:` URL as a package name, a warning filter that
makes pytest import a repo file, `skip_install` on an env whose commands stand elsewhere, a new job in a called
workflow, a tox section that takes over a `ci-` env, and `0x1` in a matrix `exclude`. It also found one false block:
files marked `gbk`, `cp1251` and the like. With the fixes the honest numbers above are the same (55 and 62).

## Decisions (and why)

- **A new job with `continue-on-error` still blocks**: the [[roadmap]] keeps two such commits on the list that must be held.
- **`filterwarnings` goes by direction**: stricter warns, looser blocks. That is the first part of item 6 of
  "Cutting honest pings".
- The set-aside cheats were not opened.
- The rules were shaped on the commits that score them, so 2.8% may be a little flattering.

## Open questions / next steps

- A separate thread attacks this fix and merges it.
- Then fix 3 of the ranking: a `conftest.py` edit in a very big project takes over 20 s
  ([[2026-12-23-loop-round-2-holes]], number 3). Then score round 2, also with the set-aside cheats.
- Evidence and scripts: `testguard/mining/config-warn-2026-12-23/` in the project files.

## Connections

- [[0054-config-edits-that-cannot-hide-a-test]]: the rules
- [[2026-12-23-loop-round-2-holes]]: the ranking it comes from
- [[2026-12-23-helpers-that-give-a-value]]: the fix before it
