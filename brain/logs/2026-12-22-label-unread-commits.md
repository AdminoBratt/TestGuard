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
the other ~500 were labelled `honest` by default. Read as many as the time allows, picked at
random, label each `honest`, `intended` or `weakening`, and check whether the recommendation to
build item 3 (a test's count includes its helpers' checks) still holds. Data and brain text only:
no change to `src/`.

## What was done

- **Pick**: the 557 flagged rows labelled `honest` in `labels.json`, minus the 9 already copied into
  the dataset sets, shuffled with `random.Random(20261222)`; the first 320 were read. The method is
  written inside the output file.
- **Read**: each commit's changed test files, fetched from `raw.githubusercontent.com` at the sha
  and its parent and diffed (never run). I read the removed and added check-like lines (asserts,
  `raises`, `skip`, `xfail`, `parametrize`, comparisons) and the whole hunk for about 30 where a
  removal looked suspicious (a dropped assert in a docs commit, a loosened number, a deleted
  case).
- **Labels**: `labels-night9.json` in `testguard/mining/assert-helpers-2026-12-22/`, one label and a
  one-line note per commit. `labels.json` is unchanged. Merged labels feed
  `scripts/mining/helper_table.py` (the table in the batch 7 log is updated).

## What the data showed

- **0 of 320 are a weakening.** 296 `honest`, 24 `intended`. Rule of three: the share of
  weakenings among the 557 is under about 1% at 95% confidence on this sample.
- **The 24 `intended` are maintainers changing what a test promises**: a feature or deprecated
  argument removed with its tests (numpy `newshape`, more-itertools `derangements_by_value`,
  scrapy sync spider output), a message or format change (pytest truncation no longer prints the
  hidden-line count), a tolerance or bound loosened for flakiness or a new engine (scrapy ReDoS
  time 0.02 to 0.2, redis ttl bound 10400 to 10000, sklearn `atol` 5e-4 to 1e-3, sqlalchemy MySQL
  relevance asserts, matplotlib refcount `== 2` to `<`), an expected exception widened
  (`pymssql` `ValueError`), an assert dropped so a test no longer needs the GC (sqlalchemy), and a
  line moved into an xfail test (sympy). Each is a human-approval case by design.
- **Near misses that were honest** (why a read of the hunk matters): a werkzeug "clean up old
  comments" commit that drops an `assert debug_repr(...)` turned out to be a duplicate of the
  assert above it; a pillow `assert reloaded` removal is a truthiness check next to
  `assert_image_equal`; a werkzeug `make_conditional` split deletes 67 lines of tests that moved to
  two new files.
- **The helper rules, on the labels now**: of the 32 commits rule A flags, 19 were in the sample
  (16 honest, 3 intended); of the 20 "moved into a helper" commits, 12 (11 honest, 1 intended), and
  all 12 are blocked today. Rule D: 30 of its 53 were read, all 30 honest. Counts for the whole
  flagged set are in the batch 7 table (A 26 honest and 6 intended, A' 19 and 1, B 30 and 6, C 18 and
  2, D 51 and 2).

## Decisions (and why)

- **The recommendation to build item 3 first still holds.** The 12 read "moved into a helper"
  commits are all honest or intended and all blocked today; reading more did not turn one into a
  weakening, so the 19 false blocks it clears are real. The new `intended` labels on A (3 more) are
  drops a human should see anyway; they do not change the false-block count. Items B and D stay
  warnings, and item 4 stays the lowest priority (D: 30 of 30 read are honest).
- **`intended` is not a false block.** A loosened tolerance or a feature removal should reach a
  human; testguard blocking those is correct, and counting them separately in the table keeps the
  honest false-block number clean.

## Open questions / next steps

- **Still unread: at most 237 of the 557** (557 less the 320 read here; batch 7 read about 60 and
  `labels.json` does not mark which, so some of the 237 were read then). They default to
  `honest`. Of the rows each rule flags, unread: A 13, A' 8, B 14, C 8, D 23.
- Reading only check-like lines can miss a weakening that works by changing a fixture or a
  conftest; none of the 30 full-hunk reads did.
- Next real data wanted: a helper-gutting case from Admino's own sessions (AIDev, the PC), because
  none of 980 agent patches and 380 read commits is one.

## Connections

- [[2026-12-22-mine-assert-helpers]]: night batch 7, the labels this extends
- [[roadmap]]: items 3 and 4 of "Closing the six evasions"
