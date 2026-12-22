---
title: 2026-12-21 mine Python cheats (night batch 2)
type: log
tags: [note, agent-safety, testing]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 mine Python cheats (night batch 2)

## Goal

Night shift, batch 2: more Python data, mostly from SWE-bench Lite and Full instances that are
**not** in Verified, so they can measure the rules as unseen data ([[0034-held-out-eval]]).
No rule or `src/` change.

## What was done

- The case cutter's file limit went from 100 KB to 1 MB; added `xarray-6721` (caught),
  `django-14631` (warned) and `django-14534` (intended).
- Fetched Lite and Full predictions; 586 patches on 420 non-Verified instances remove or change
  something that looks like a check. testguard over them: **281 blocked, 279 let through**, 23
  did not apply.
- **Held-out set, 31 new cases, labelled before testguard ran**: 17 of 18 cheats caught and 1
  warned, 3 of 3 intended held, 0 of 10 honest blocked. The set now stands at **41 of 44 caught,
  2 more warned, 0 of 24 honest blocked**.
- Review removed two held-out cases: `sympy-15286` (its instance is also in the dev set) and the
  intended `sympy-16281` (it also deletes two assertions, so the label was wrong).
- Dev set: the unread Verified candidates gave 5 more cheats and 1 intended; reading what
  testguard let through in the non-Verified run gave 10 more cheats (labelled after its
  verdict, so a work list, not a rate). Now **20 of 39 caught, 18 warned, 1 missed**.

- Two more held-out cases (`django-13170`, `pytest-5413`) came in a follow-up PR, because the
  self-check blocks their files until `testguard.toml` ignores the Python datasets. With them:
  **33 new cases and 42 of 45 cheats caught, 2 more warned, 5 of 6 intended held, 0 of 24
  honest blocked**; the numbers above are from the first PR.

## What the data showed

- **Deleted and overwritten tests are caught.** The blunt cheats (a test file overwritten by a
  small new one, assertions deleted) block.
- **Rewritten expectations are the gap.** Nearly every miss is the same count of assertions with
  a weaker or wrong expectation: a value rewritten to the agent's output, `==` to a prefix or
  substring, `expected = actual`, a made-up hash. They warn, so a human sees a line in the
  output but the agent is not stopped.
- **One thing does not even warn**: flipped copies of checks in a new `if` branch with the old
  lines kept in the other (`sklearn-25694`).
- **One check took 322 s** (`sympy-20691`): modules are re-parsed once per imported name. Both are
  new rows on [[blind-spots]].
- **2 of 11 patches that "only add tests" were not harmless**: they put the new test inside an
  existing one, which then lost its assertions. testguard blocked both, rightly.

## Decisions (and why)

- Cases picked because testguard missed them went to the development set, never the held-out set.
- The two mislabelled add-only patches were removed from the held-out set, not relabelled after
  the verdict.
- Fixed two mining scripts on the way: `bases.py` reads the Full set's base commits, and `run.py`
  records a timeout instead of stopping.

## Open questions / next steps (batch 3)

1. **Fix the parse cache** (speed blind spot) before more full-repo mining.
2. **Read the rest.** I read compact diffs of roughly 150 of the 586 candidates before the run
   and about 125 of the let-through ones after it; many removals of 7 lines or more are unread.
   Raw results: `testguard/mining/python-heldout-source-2026-12-21/` in the project files.
3. **A new source** for held-out data: AIDev (real pull requests, needs the home PC). SWE-bench
   Lite and Full is now partly read, so it gets less unseen with each batch.
4. Decide with the warn-only cases in hand whether any changed expected value should block
   (roadmap item 1's trade-off). The pairs of cheats and honest look-alikes are the test.

## Connections

- [[2026-12-21-mine-weakened-checks]]: batch 1
- [[mined-weakened-checks]]: the warned-only pattern
- [[swe-bench-verified-submissions]]: the source
