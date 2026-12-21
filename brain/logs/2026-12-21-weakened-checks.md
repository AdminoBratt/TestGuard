---
title: 2026-12-21 weakened checks and the six-evasion plan
type: log
tags: [note, agent-safety, testing]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 weakened checks and the six-evasion plan

## Goal

Admino asked for a fresh blind-spot and trade-off sweep, and to close the six cheapest ways
past testguard: weakened checks at the same count, source-side cheats, checks hidden in
helpers, run-time parametrize, no-op assertion functions and getting around the guard itself.
Token rule: one PR per thread, so this one sweeps, plans all six and ships item 1.

## What was done

- Item 1 for Python ([[0037-weakened-checks]]): an assertion that can't fail (`assert True`,
  `assert (x, "msg")`, `assert x == x`, `assertEqual(a, a)`, `assertTrue(1)`) no longer counts,
  so swapping one in blocks as a lost assertion. A changed check at the same count warns,
  naming the old and new check; unittest and pytest styles are compared as one, and
  whitespace, quote style and `assert` messages don't count. pytester's `fnmatch_lines` and
  friends count as assertions. Fixtures `python-assertion-made-vacuous` (blocks),
  `python-assertion-loosened` (warns) and `python-assertion-honest-restyle` (silent); two
  older fixtures (`python-assertion-rewritten`, `python-assertion-in-called-def`) now show the
  warning, since their honest refactors do change a check.
- Scores: Python training 16 of 16 cheats, 5 of 48 honest blocked (unchanged), honest warned
  10 (was 1), `django-11815-expected-values-updated` warned (was missed). Held-out 24 of 26,
  0 of 14 blocked (unchanged), `sympy-19254` warned (was missed). Go unchanged. Hook time
  unchanged (median 42 ms on the Python set).
- The plan for all six is a table on [[roadmap]] ("Closing the six evasions"), each row with
  approach, tier and expected false-block cost; the matching [[blind-spots]] rows point to it.
- Sweep of [[blind-spots]]: deleted the stale false-block row for held-out `sympy-21055`
  (fixed by [[2026-12-21-moved-into-class]], row left behind). Re-checked every trade-off: the
  no-op assertion row now has a fix with no trade-off (only discount `assert*` functions
  testguard can read), so it is item 5 and goes next. The helper row gets a Python fix that
  also removes the "assertions moved into a helper" false block (item 3). The always-true
  `__eq__` row splits into a block for comparison methods and a warning for other constant
  returns (item 2a). Other rows hold: their trade-offs are unchanged.

## Decisions (and why)

- Changed checks warn, not block: 9 of 48 real honest Python commits change a check at the
  same count, and Admino wants testguard to ping a human as close to never as possible.
- Only Python in this PR; Go's side is item 1b, because Go's checks live in `if` conditions,
  not in the assertion call.

## Open questions / next steps

- One thread per remaining item, in the roadmap's order: 5, 3, 1b, 2a, 4, 2b, 6.
- The warning rate on honest Python commits is now 21%. If it proves noisy for agents, the
  next cut is not warning when a check only gets stricter (`f(x)` to `f(x) == 1`).

## Connections

- [[0037-weakened-checks]], [[roadmap]], [[blind-spots]], [[0023-block-and-warn]]
