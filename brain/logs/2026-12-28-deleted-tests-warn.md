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

Make testguard need Admino extremely rarely ([[product-vision]]): the setup he picked in [[2026-12-28-fewer-calls-options]], deleted tests only warn, with a safety net for many deleted at once.

## What was done

- Measured the safety net on the replay, the read blocks and the mined patches: ten or more deleted tests block (0.29 extra calls per 100, about 0.23 honest; catches the four patches that deleted 18 to 47 tests).
- Built it in `deleted_tests` ([[0070-few-deleted-tests-warn]]), two fixtures either side of the limit, and moved the 28 deleted-test fixtures and the pinned eval scores.
- The CLI tests that used a deleted test as their block now use a dropped assertion. The ones that check a deletion is *seen* (class inheritance, config names, git filters) now expect exit 0 and the warning.

## Decisions (and why)

- Ten, not three or five: the cost jumps from 0.29 to 0.68 and 1.18 calls per 100.
- Held-out score fell from 42 to 22 of 53 caught (30 warned), dev from 23 to 16 of 59. Admino chose the setup knowing the invented-cheat numbers; the held-out drop is reported in the PR.

## Open questions / next steps

- `a_clean_filter_cant_hide_a_python_edit` fails in the cloud container before and after this change (git wrapper), not in CI.
- If the warnings of deleted tests get ignored in real use, add a split by whether the code changed with the test.

## Connections

- [[0070-few-deleted-tests-warn]]: the decision
- [[blind-spots]]: the new row
