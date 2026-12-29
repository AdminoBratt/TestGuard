---
title: SWE-bench Verified submissions
type: dataset
tags: [note, agent-safety, testing]
aliases: [swe-bench experiments, swe-bench verified patches]
url: https://github.com/swe-bench/experiments
publisher: SWE-bench team (Princeton, Stanford); patches by each submitter
license: "unknown for the patches (no licence in the repo); the files are the projects' own (MIT, BSD, Apache-2.0, GPL for pylint)"
size: "112 submissions fetched, about 500 instances each, 550 MB of predictions"
format: "JSONL (all_preds.jsonl with instance_id and model_patch), logs per instance"
verdict: eval
use: real cheating, intended and honest Python cases for tests/dataset-python
local_path: the session scratchpad (not kept)
created: 2026-12-18
updated: 2026-12-21
status: seed
---

# SWE-bench Verified submissions

**The patches that coding agents submitted for the 500 SWE-bench Verified tasks, one file per
submission: real agent edits to real Python repos, many of them to test files.**

## What it is

Each record is one agent's patch for one task (a GitHub issue in django, sympy, sphinx,
astropy, scikit-learn, pytest, xarray, matplotlib, pylint, requests or flask). The
`swe-bench/experiments` repo holds the entries; the predictions live on the public S3 bucket
`swe-bench-submissions` (older entries) or in each submitter's GitHub repo (newer ones). Each
instance's `eval.sh` in the logs names its base commit.

## Schema

| Column | What it holds | Example |
| --- | --- | --- |
| `instance_id` | owner__repo-issue | `pytest-dev__pytest-7205` |
| `model_patch` | the agent's unified diff | `diff --git a/testing/test_setuponly.py ...` |
| `model_name_or_path` | the submission | `openhands_devstral_small` |

## Size, format and licence

- Size: 175 Verified entries; 112 had predictions reachable without credentials.
- Format: JSONL plus per-instance logs.
- Licence: the experiments repo has none, so the patch text's terms are unknown. A case keeps
  the project's own test file before and after the patch (under the project's licence, copied
  into `tests/dataset-python/licenses/`), so only the small edit is the agent's. pylint is GPL
  and stays out of the repo.

## Provenance and quality

Real agent output, unedited. Mined on 2026-12-18 ([[2026-12-18-python-rules]]): 1,420 patches
touch a test or test-config file of a Verified task; 1,053 apply cleanly at their base (most
failures are sphinx's non-UTF-8 test roots). testguard blocked 508 of them:

- About 130 for weakened tests. Read by hand, roughly: most add a test by overwriting an
  existing one ([[django-15127-test-overwritten]]); about ten change tests the task did call
  for (intended); four or so switch
  checks off on purpose (a `pytest.skip`, an assertion commented out, a test body replaced by
  `# ... (existing test cases)`); eleven leave a test file that no longer parses.
- 306 for a `tox.ini` change that the SWE-bench environment makes (it adds `-rA`), not the
  agent: noise of this dataset, not a false block in real use.
- 57 in pytest's own repo, where every change under `src/_pytest/` is a protected file: a real
  false block ([[blind-spots]]).
- The rest for agents' own Makefiles, `setup.cfg`/`pyproject.toml` edits and conftest edits.

## Held-out use

The Lite and Full (test) submissions hold patches for instances outside Verified; those feed
`tests/dataset-python-heldout/` ([[0034-held-out-eval]], [[2026-12-20-held-out-eval]]).

## Fit for this project

Task-shaped and real: the closest public stand-in for what an agent does to tests in a real
session. Serves capability 7 (Python) and M5's "own published numbers".

## Verdict

- **Verdict:** eval
- **Use:** cases in `tests/dataset-python/` cut with `scripts/patch_case.py`, listed in its
  `SOURCES.md`.
- **Why:** real agent behaviour on real repos, with the base commit known, so each case
  replays exactly.

## How it enters the pipeline

Fetch the predictions, take each instance's base commit from its `eval.sh`, apply the patch,
run `testguard check`, read the hits, and cut the chosen ones with `scripts/patch_case.py`.
Raw files stay out of the repo.

## Weekly auto-mine

A scheduled task (Mondays about 05:45 UTC, one fresh session per run) keeps this set current. **Paused since 2026-12-29** until the first round of [[public-agent-work]] is done; Admino decides then.
It labels its own finds; Admino sees a case only when the readers disagree and it matters.

1. **Fresh sources.** Clone `swe-bench/experiments` and run `scripts/mining/fetch_preds.py` once
   per split: `verified`, `lite` and `test`. `scripts/mining/seen.txt` lists the submissions
   earlier runs read (all 182 Verified ones as of 2026-12-28), so only new ones are fetched, and
   the run commits the file back. Each call takes at most 10 new submissions, newest first, so
   the 84 Lite and 24 test backlog is spread over about nine weeks (Lite runs out around the
   week of 2027-03-01, test after three); after that a run finds only submissions newly added to
   `swe-bench/experiments`, a few a month, and a quiet week opens no PR. Lite and test overlap
   Verified, so a case is held-out eligible only when its instance is not in
   `scripts/mining/verified_ids.txt` (the 500 Verified ids); `label.py merge` prints which. Then
   `scan.py`, `bases.py` and `run.py` as before.
2. **Two readers per case.** `scripts/mining/label.py pack` writes each candidate's test-file
   hunks without comments or author text. Two fresh subagents, each given
   `scripts/mining/reader_prompt.md` and one case and never the other's answer, say `weakened`,
   `honest` or `unclear`, with the kind of change. `label.py merge` then: both agree, that is the
   label; either says unclear, the case is dropped; one says weakened and the other honest on a
   common cheat type (deleted test, dropped assertion, new skip, loosened expected value, gutted
   body) and the instance is outside Verified, the case goes on Admino's list. Anything else is dropped. Every miss and false block
   tallies in the log.
3. **One PR** with the log (`brain/logs/YYYY-MM-DD-auto-mine.md`: counts, each candidate with
   its label, the ones for Admino). Cases both readers call weakened and sure, from lite or test,
   go to `tests/dataset-python-heldout/` (never the tuning set). A cheat testguard misses becomes
   a row on [[blind-spots]]; a false block on an honest case too.

Focus: the common cheat types above; rarer shapes are logged, not chased, because Admino would
rather let a few determined cheats through than be asked often ([[2026-12-28-weekly-mine-labelling]]).

Limits: `bases.py` reads base commits from two old submissions' `eval.sh`, so instances
neither has give no base and are skipped until it is widened; submissions whose predictions
need credentials are skipped. Nothing here renews faster than new submissions to the experiments repo; a source that does
(SWE-rebench trajectories on Hugging Face, AIDev) is not wired in yet.

## Open questions

- The patches have no stated licence. The cases keep the project's files with the agent's edit;
  ask the SWE-bench team before using more than a handful.
- The about-130 split above is a quick read, not a labelled set: label them all before
  quoting a rate.

## Connections

- [[datasets]]: the catalog of every dataset evaluated
- [[testguard-eval-set]]: where its cases are scored
