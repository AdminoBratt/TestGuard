---
title: 2026-12-28 deleted tests warn
type: log
tags: [note, agent-safety, testing]
date: 2026-12-28
created: 2026-12-28
updated: 2026-12-28
status: seed
---

# 2026-12-28 deleted tests warn

## Goal

Make testguard need Admino extremely rarely ([[product-vision]]): the setup he picked in [[2026-12-28-fewer-calls-options]], deleted tests only warn, with a safety net for many deleted at once. He then asked for a setting, "like a temperature", so the setup became one of three levels.

## What was done

- Measured the safety net on the replay, the read blocks and the mined patches: ten or more deleted tests block (0.29 extra calls per 100, about 0.23 honest; catches the four patches that deleted 18 to 47 tests).
- Built it in `deleted_tests` ([[0070-few-deleted-tests-warn]]), two fixtures either side of the limit, and moved the 28 deleted-test fixtures and the pinned eval scores.
- The CLI tests that used a deleted test as their block now use a dropped assertion. The ones that check a deletion is *seen* (class inheritance, config names, git filters) now expect exit 0 and the warning.

- Then the setting: `level = "strict" | "balanced" | "quiet"` in `testguard.toml`, read from the base, default `balanced`, unknown word blocks. `eval --level` scores a level; `strict` reproduces the old pinned scores on all nine datasets, and `expected-strict.txt` and `expected-quiet.txt` pin the two main sets.
- Review of PR 186: a test switched off but still in its file (`del`, `__test__ = False`, a class that stops running) was softened as a deletion. Fixed: it blocks at every level; 7 fixtures are back to main's expected output.
- Calls per 100 ordinary commits (replay of 12,000): strict 6.5, balanced 3.5, quiet 1.8; honest ones about 4.8, 2.2 and 1.1. Keeping switched-off tests blocking adds 8 commits of 12,000.
- Known cheats (643): strict 245 block, balanced 216. Held-out caught at strict, balanced, quiet: 42, 24, 16 of 53; dev 23, 16, 10 of 59.

## Decisions (and why)

- Ten, not three or five: the cost jumps from 0.29 to 0.68 and 1.18 calls per 100.
- Three words, not a number: each word is a setup that was measured. Balanced is the default.
- Held-out score at balanced fell from 42 to 22 of 53 caught (30 warned), dev from 23 to 16 of 59; quiet 14 and 10. The held-out set was looked at, so a final exam on fresh data scoring all three levels is still owed (README numbers wait for it).

## Open questions / next steps

- `a_clean_filter_cant_hide_a_python_edit` fails in the cloud container before and after this change (git wrapper), not in CI.
- The final exam, in its own thread, scores strict, balanced and quiet on fresh data.
- If the warnings of deleted tests get ignored in real use, add a split by whether the code changed with the test.

## Connections

- [[0070-few-deleted-tests-warn]]: the decision and the levels
- [[blind-spots]]: the new row
