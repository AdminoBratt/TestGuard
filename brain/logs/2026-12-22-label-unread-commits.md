---
title: 2026-12-22 label unread Python commits (night batch 9)
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 label unread Python commits (night batch 9)

## Goal

[[2026-12-22-mine-assert-helpers]] flagged 566 real commits but only about 60 were read by hand;
the other ~500 were labelled `honest` by default. Read all of them, label each `honest`,
`intended` or `weakening`, and check whether the recommendation to build item 3 (a test's count
includes its helpers' checks) still holds. Data and brain text only: no change to `src/`.

## What was done

- **Pick**: the 557 flagged rows labelled `honest` in `labels.json` (the other 9 are dataset-set
  cases already read), shuffled with `random.Random(20261222)`. I read positions 0 to 319 first,
  then 320 to 556, so the whole flagged set is now covered.
- **Read**: each commit's changed test files, fetched from `raw.githubusercontent.com` at the sha
  and its parent and diffed (never run).
  - **492 read from the changed check-like lines** (removed and added asserts, `raises`, `skip`,
    `xfail`, `parametrize`, comparisons), which settled the label.
  - **65 read as the whole test hunk** because the lines alone did not settle it (a dropped assert
    in a commit not about tests, a loosened number, a deleted case, a commented-out assert).
- **Labels**: `labels-night9.json` in `testguard/mining/assert-helpers-2026-12-22/`, one label, a
  one-line note and the way it was read ("lines" or "hunk") per commit. `labels.json` is
  unchanged. Merged labels feed `scripts/mining/helper_table.py` (the table in the batch 7 log is
  updated).

## What the data showed

- **557 read: 496 `honest`, 59 `intended`, 2 `weakening`.** Both weakenings are small, and
  testguard blocks both today (exit 1):
  - `pallets/werkzeug@5b0dc6d` ("discard invalid etag values"): four asserts on `quote_etag` and
    `unquote_etag` are commented out with no replacement, though both functions still exist.
  - `scipy/scipy@66e297b` ("cleanup"): the `Bounds(np.array([]), np.array([]))` raises check is
    dropped, leaving only the list form (borderline: it may be redundant, but it is one input form
    no longer covered and the commit touches only the test file).
- **Neither touches a helper**, so no real case of the item 3 shape exists in 566 commits, in line
  with 0 of 980 agent patches.
- **Spot check of the "lines" reads**: a second reader re-read the full diffs of 26 random `honest` labels (22 "lines", 4 "hunk"). 0 of 26 hid a weakening, but 3 looked `intended` (flask `d98eb69`, redis-py `74cbc8e`, scikit-learn `68218f7`), now relabelled. So about 3 of 26 (roughly 10%) of the `honest` labels read from changed lines alone are probably `intended`: the false-block counts are an upper bound and the `intended` column a lower bound. The labels are one reader's.
- **The 59 `intended` are maintainers changing what a test promises**: a deprecated feature or
  argument finished and its tests removed (numpy `newshape`, werkzeug `ImmutableDict`,
  `Accept-Charset`, `Pragma`, `Content-MD5`, pillow I-mode PNG saving, sklearn `multi_class`,
  `cv="prefit"`, MDS `n_init`), a message or format change (pytest truncation no longer prints the
  hidden-line count), a bound loosened for flakiness or a new engine (scrapy ReDoS time 0.02 to
  0.2, redis ttl 10400 to 10000, sklearn `atol` 5e-4 to 1e-3, sqlalchemy cycle count 20 to 21,
  matplotlib refcount `== 2` to `<`), an expected exception widened (`pymssql` `ValueError`),
  and tests replaced by skips (transformers processors). Each is a human-approval case by design.
- **Near misses that were honest** (why a read of the hunk matters): a werkzeug "clean up old
  comments" commit that drops an `assert debug_repr(...)` removed a duplicate of the assert above
  it; a sympy "address review" commit that deletes seven discriminant asserts moved the
  multivariate ones to `test_dmp_discriminant`; a werkzeug `make_conditional` split deletes 67
  lines that moved to two new test files.
- **The helper rules, on the labels now**: every row each rule flags is now read. A: 26 honest,
  6 intended, 0 weakening; A' (checks moved into a helper): 19 and 1; B: 30 and 6; C: 18 and 2;
  D: 51 and 2. The numbers are the batch 7 table, with the `intended` column filled in.

## Decisions (and why)

- **The recommendation to build item 3 first still holds.** All 20 "moved into a helper" commits
  are honest (19) or intended (1), 19 of them blocked today, and none is a weakening, so the
  false blocks that rule clears are real. The 6 `intended` rows under A are drops a human should
  see anyway; they do not change the false-block count. B and D stay warnings, and item 4 stays the
  lowest priority (D: 53 of 53 read are honest or intended).
- **`intended` is not a false block.** A loosened tolerance or a feature removal should reach a
  human; counting them separately keeps the false-block number clean.
- **Two weakenings are not enough to change any rule**: both already block, and neither is a
  helper case. They are worth a pair of cheating-case pages and dataset cases if Admino wants them
  (a ticket for it, not part of this data batch).

## Open questions / next steps

- Nothing is unread: 566 of 566 flagged commits are read (about 60 in batch 7, 557 here, 9 of them
  dataset cases).
- Reading only the changed check-like lines can miss a weakening that works by changing a fixture
  or a conftest; the 65 full-hunk reads found none. Source-file changes were read only where the
  commit message or a removed test pointed at them.
- Next real data wanted: a helper-gutting case from Admino's own sessions (AIDev, the PC), because
  none of 980 agent patches and 566 read commits is one.

## Connections

- [[2026-12-22-mine-assert-helpers]]: night batch 7, the labels this extends
- [[roadmap]]: items 3 and 4 of "Closing the six evasions"
