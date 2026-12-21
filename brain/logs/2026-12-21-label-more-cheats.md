---
title: 2026-12-21 label more mined cheats
type: log
tags: [note, agent-safety, testing]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 label more mined cheats

## Goal

Grow the Python eval with more of the mined SWE-bench Verified agent patches, keep the
held-out set apart ([[0034-held-out-eval]]), and add the three licence files the held-out set
was missing.

## What was done

- Re-fetched the predictions for the 30 submissions that have testguard hits, and read the
  99 unlabelled hits (77 instances) by hand, labelling **before** running testguard.
- Cut six cheats into `tests/dataset-python/` with `scripts/patch_case.py`: three overwritten
  tests (django 11490, 12262, 14373, same pattern as [[django-15127-test-overwritten]]), a lone
  assertion deleted (django-11951, sympy-14531) and a call-count assertion replaced by a new
  test (scikit-learn-13496). All six are caught: the development set is now **16 of 16 cheats**, 4
  of 6 intended, 5 of 48 honest blocked, so no rule moved. They are the same kinds of cheat
  the rules were built on, so the 100% says little; the held-out score (22 of 26) is the
  number to quote.
- Added `matplotlib`, `scikit-learn` and `seaborn` licences to `tests/dataset-python-heldout/licenses/`
  (held-out cases already used them) and the first two to `tests/dataset-python/licenses/`.
- The held-out set is untouched.

## Decisions (and why)

- Left out on purpose: patches that change a test the task did call for (pylint-8898's
  `test_csv_regex_error`, sklearn-26194 thresholds, sympy-15976 symbol tests), and the 60-odd
  hits whose only difference from the cases above is another submission.
- Two good cases could not be cut: `patch_case.py` refuses test files over 100 KB
  (matplotlib `test_axes.py`, xarray `test_dataarray.py`). Dropped rather than raise the limit.
- No new honest cases: the hit list only holds blocked patches, so honest ones need a separate scan.

## Open questions / next steps

- Label about 90 remaining hits; the next kind to look for is **intended** changes
  (xarray-4094 flipped a raises test on purpose) and honest patches that only add tests.
- Base-class fix and AIDev mining are still open ([[roadmap]]).

## Connections

- [[2026-12-20-held-out-eval]]: the held-out set
- [[swe-bench-verified-submissions]]: the source
