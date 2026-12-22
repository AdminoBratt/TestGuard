---
title: "2026-12-22 expected values behind names"
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 expected values behind names

## Goal

The first fix of round 1 of the [[improvement-loop]]: warn when an expected value changes behind a
name (`expected = 5` to `expected = 4`), without blocking more honest work.

## What was done

- New rule and `src/expected.rs` ([[0050-expected-values-behind-names]]), with fixtures
  `python-expected-value-changed` and `python-expected-value-honest`.
- Reran round 1's fresh cheats and its 2,313 commits from 50 projects, `main` against this change:

| Measure | Before | After |
| --- | --- | --- |
| Fresh cheats with an expected value behind a name | 0 of 12 warned | **10 of 12 warned** |
| All 92 fresh cheats | 2 blocked, 2 warned | 2 blocked, 13 warned |
| Honest commits warned (1,870) | 351 | 384: **33 newly pinged, 1.8%** |
| Honest commits blocked | 74 | 74, the same ones |
| Time per check, 60 honest commits, best of 4 | median 0.126 s, 90th percentile 0.269 s | median 0.127 s, 90th percentile 0.268 s |
| Eval sets | | same cheats caught; 2 more honest cases warn in `tests/dataset-python` |

- The rule fires on 59 of the 1,870 (3.2%); 26 of those already had a warning or a block.
- I read all 33. They are honest: a longer error message, a new field in a response, a counter in a
  constant (`max_cache_size`). Three only rewrite a string: `"a" + "b"` to `"ab"`, `.format` to an
  f-string (both flask-login), and text wrapped in `textwrap.dedent` (yapf).

CI on Windows found a bug before review: a multi-line string compared differently with `\r\n` line
ends, so a change of line endings alone would have warned. Python reads both the same, and now so does
the rule (test in `tests/fixtures.rs`).

The review of PR 122 found two more holes, both closed: a new value testguard can't read (`from .want
import W as expected`, `_, expected = divmod(4, 5)`) passed, and quotes at the ends of a string were
ignored (`"'4'"` to `"4"`). The recount gives the same 33 honest pings and the same 74 blocks. The review
also ran 65 of the 72 agent patches: 47 now warn, from 0, and none block.
Timed again with these fixes, 40 commits: the median check takes 2% longer than on `main`.

The time sample leaves out commits that take over 3 s. The
fresh cheats were known while the rule was written, so the 10 of 12 is not a held-out score.

## Decisions (and why)

- **No narrowing**: the real rate is the estimated one.
- **Calls and bigger expressions stay out** (`Decimal("5")`, `WANT["total"]`): they were probed, get
  through, and are on [[blind-spots]]. Each needs its own count of honest pings first.

## Open questions / next steps

- A separate review thread attacks this fix and merges it.
- Then the second fix of the round: a test without an assertion that loses its call.
- The forms on [[blind-spots]] are the first candidates if a later round finds them in real patches.

## Connections

- [[0050-expected-values-behind-names]]: the rule
- [[2026-12-22-loop-round-1-holes]]: the ranking it comes from
- [[loop-stats]]: gets its row when the round is scored
