---
title: 2026-12-21 mine honest Python commits (night batch 3)
type: log
tags: [note, agent-safety, testing]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 mine honest Python commits (night batch 3)

## Goal

Batches 1 and 2 were mostly cheats. Admino wants testguard to ping a human as close to never as
possible, so batch 3 measures **how often honest work is pinged, and why**, on Python projects the
other sets don't cover. No rule or `src/` change.

## What was done

- **729 real commits from 19 Python libraries and apps**, the newest 40 per project that touch a
  test file: werkzeug, jinja, markupsafe, itsdangerous, starlette, fastapi, pydantic, marshmallow,
  tornado, aiohttp, celery, arrow, tqdm, more-itertools, pip-tools, packaging, structlog, loguru,
  jsonschema (mkdocs gave none). None is in another Python set.
- **Labelled before testguard ran** (`scripts/mining/honest_scan.py`, pass 1, from git alone):
  `keeps` = every test function still exists, none lost an `assert`/`raises` call, no skip or xfail
  mention added: **587**. `changes` = something was removed or skipped: 140. Two files didn't parse.
- `testguard check <commit>^` on each, **60 s limit**: **no timeouts**. Median 0.36 s, 90th
  percentile 4.9 s, slowest 25.4 s; celery's median is 12 s.
- Causes counted by `scripts/mining/tally.py` from testguard's own message for each finding.
- A compact stratified set (cut by `scripts/dataset_case.py`): `tests/dataset/python-honest-dev`
  (14 cases from 7 projects) and `tests/dataset/python-honest-heldout` (14 from 12 other
  projects), under `tests/dataset/` so `testguard.toml` already ignores them. Each case's verdict
  was checked against the full-repo run; two that differed (the cut dropped a file the verdict
  needed) were removed.

## What the data showed

**587 honest commits: 452 clean (77.0%), 87 warned (14.8%), 48 blocked (8.2%).** A human is
pinged only by a block, so the blocks matter most.

| Cause of the block (honest commits; one commit can have several) | Commits | Saved if only this cause were fixed |
| --- | --- | --- |
| `tox.ini`, `Makefile`, `.travis.yml` (test runner config) edited | 27 | 12 |
| CI workflow edited | 22 | 5 |
| `pyproject.toml` or `setup.cfg` test settings edited | 11 | 3 |
| a `conftest.py` pytest hook edited | 5 | 5 |
| assertions lost (a check moved or a version branch dropped) | 3 | 3 |
| skip count up (a skip mark moved to module level, an `importorskip`) | 2 | 2 |

- **43 of 48 blocks are edits to config files or a conftest hook**, not to a test. Over a third
  are the same few edits: dropping or adding a Python version (`drop python 3.10`), a dependency
  bump, a lint or type-check env, a publish step.
- A first-pass scan of the changed config lines (words like `addopts`, `testpaths`, `-k`,
  `--ignore`, `skip`, `fail_under`, a pytest command; `scripts/mining/config_diff.py`) finds
  **no test-selecting word in 19 of the 38 config-only blocks**. A keyword scan, not a proof:
  I judged those by subject line and changed lines, not every one in full.
- **Warnings: 79 of 87 are "changed what an assertion checks".** Read 14 at random: 8 changed an
  expected value or exception because the behaviour changed (a new locale word, a new reason
  phrase), 4 were refactors that keep the meaning (`text_type(x)` to `str(x)`, a helper replacing
  an inline `assertWarns`), 2 swapped the tested call for its replacement after a deprecation. 26 commits warn for a conftest edit outside its hooks
  (15 of them only that). 3 warn for fewer parametrized cases.
- **Blocked commits that lost a check on purpose** ("changes" label, 140): 103 blocked, 7 warned,
  30 let through. Of the blocked: 36 removed a test while another was added in the same file
  (renames, splits and merges; not read one by one), 23 removed one with none added, 17
  added a skip or xfail mention (mostly `skipif` on a library or Python version), 16 lost checks,
  11 deleted a whole test file (a rewritten module). Not hand-labelled as a set.
- **The false blocks that need a rule change, not a config reading**: `pip-tools@97ed255` moved a
  `pytest.raises` into a parametrize argument (1 check to 0); `pydantic@57ffc4a` moved per-test
  `skipif` marks to a module-level `pytestmark` (labelled intended: it skips more tests).
  `celery@13d88ca` blocked on the full repo ("gained skips" on three tests after a nested
  `raise SystemExit(3)` task appeared in `setup_method`) but not on the cut case, so the cause
  isn't known: needs another file; on [[blind-spots]].
- **Speed**: 46 of 729 checks took over 10 s, all in celery, tornado and aiohttp, which is the
  parse-cache row on [[blind-spots]]; the hook budget is 100 ms.
- **Dataset scores** (stratified, not rates): dev 4 of 12 honest blocked, 2 more warned, 2 of 2
  intended held; held-out 4 of 13 honest blocked, 3 more warned, 1 of 1 intended held.

## Decisions (and why)

- Honest cases went to **two new folders** under `tests/dataset/`, not into `dataset-python*`:
  config edits in cases under those two would trip testguard's own check on this PR (they need a
  `testguard.toml` ignore, which only Admino can approve). `tests/dataset/` is already ignored.
- Dev and held-out use **different projects**, so no task is in both and none is in the older sets.
- A case stays only if its cut gives the verdict of the full-repo run.
- `keeps` is a mechanical label and can be wrong (two tqdm commits it called honest drop a Python 2
  branch on purpose); the hand-read ones were moved to `intended`.

## Open questions / next steps

1. Build the ranked plan in [[roadmap]] ("Cutting honest pings"): rule 1 (harmless config edits)
   would clear about 19 of 48 blocks, rule 2 (conftest hooks that don't decide what runs) 5 more.
2. Fix the parse cache before more full-repo mining: celery needs 12 s a check.
3. Decide whether a warning that the agent sees but no human does counts as a "ping".
4. Read the 140 `changes` commits properly; 36 may be honest renames or merges.

## Connections

- [[2026-12-21-mine-python-batch-2]]: batch 2 (cheats, the held-out set)
- [[2026-12-21-mined-skip-helpers]]: the first pings hunt, picked by blocks
- [[0026-python-protected-parts]]: the protected config the blocks come from
- [[blind-spots]]: the rows this batch adds
