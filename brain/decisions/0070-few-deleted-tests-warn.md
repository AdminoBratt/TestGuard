---
title: "ADR 0070: a few deleted tests warn, ten or more block"
type: decision
tags: [note, agent-safety, testing]
aliases: [deleted tests warn]
created: 2026-12-28
updated: 2026-12-28
source: "[[2026-12-28-fewer-calls-options]]"
status: seed
---

# ADR 0070: a few deleted tests warn, ten or more block

Status: accepted (Admino, 2026-12-28). Changes [[0008-deleted-test-rule]] and [[0023-block-and-warn]] on one point.

## In short

A change that deletes **nine or fewer** tests now only **warns**; **ten or more** still block. Admino would rather let a few more cheats through so that testguard needs
him extremely rarely ([[2026-12-28-fewer-calls-options]]).

## Context

Deleted tests were 502 of the 777 blocks in the replay of 12,000 commits (65%). In the 147 blocks read by hand, 83 of 100 deleted-test blocks were honest (the tests went with the code they covered).
Warning on them alone takes calls from 6.5 to 3.1 per 100 commits, about 1.9 of them honest instead of 4.8.

## Decision

- `deleted_tests` returns warnings when the commit deletes fewer than `MANY_DELETED` (10) tests, and blocks as before at 10 or more.
- Lost assertions, new skips, protected files and the rest still block.
- Why 10: it adds 0.29 calls per 100 commits (about 0.23 honest) and catches the 4 patches in the mined agent set that deleted 18 to 47 tests. 5 would add 0.68 per 100; 3, 1.18.

## Consequences

- **Price:** a single deleted test no longer blocks. In the 51 readable agent patches that block only for deleted tests, about 10 weakened a test (mostly by overwriting it with the agent's own), 2 of them only 3 tests (django-11066, sympy-15976 gutted 47 assertions in 3 tests).
  Those only warn now. On the held-out set 20 of the 42 caught cheats became warned (42 to 22 of 53); on the dev set 7 (23 to 16 of 59). The pinned `expected.txt` files moved by that much.
- Invented cheats: 38 of 214 known blocking cheats are deleted-test cheats and stop blocking.
- Rust: one constant and a loop that flips `warn` on the findings; no new type.
- Fixtures: `python-nine-tests-deleted` (warns) and `python-ten-tests-deleted` (blocks) sit either side of the limit. The CLI tests that used a deleted test as their example of a block now use a dropped assertion.
- Revisit if real use shows too many warnings ignored, or the held-out loss matters more than the calls saved.

## Connections

- [[0008-deleted-test-rule]]: the rule this changes
- [[blind-spots]]: the row for few deleted tests
