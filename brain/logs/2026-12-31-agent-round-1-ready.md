---
title: 2026-12-31 agent round 1 ready
type: log
tags: [note, agent-safety, testing]
date: 2026-12-31
created: 2026-12-31
updated: 2026-12-31
status: seed
---

# 2026-12-31 agent round 1 ready

## Goal

Get the first round of 400 public agent pull requests ready to run on Admino's laptop: scripts, the sample, the rules for labels before any scoring, and a try-out. Also record the demo GIF and the Rattle spike as dropped.

## What was done

- Wrote `scripts/mining/agent_round.py` (`pick`, `run`, `pack`, `merge`) and a test. `pick` read AIDev over Hugging Face from the cloud in under a minute: `pull_request`, `repository` and four columns of `pr_commit_details` (the 12 GB file is only read column by column).
- Ranked 800 PRs (400 + 400 reserve) into `scripts/mining/agent_round_sample.jsonl`: equal shares per agent, at most 3 per repo, permissive licences.
- Try-out of `run` on the first 8 ranks with a build of main (0.1.0): 5 usable passes and warnings, one block, 2 skips, 62 seconds in all. The blocked PR deleted 3 tests; the warnings were changed checks and a changed helper.
- Wrote the rules in [[agent-round-1]]: sample, run, labels, numbers, predictions, laptop needs.
- Dropped the demo GIF and the Rattle spike in the roadmap, the hub and [[0032-fixer-agent]].

## Decisions (and why)

- **The base is the parent of the PR's first commit,** found from the dataset's commit list; PRs with merge commits or rebased heads are skipped and counted. Simple and exact, and it never guesses a base.
- **Shallow fetch per PR, folder deleted after:** disk stays small and no repo is cloned whole. The price is a fetch per PR.
- **Readers are blind to testguard's verdict** (the weekly mine showed it), and hints are read after the blind labels. The plan said hinted first; this is cleaner, and the difference is still measurable.
- **Equal shares per agent** so the small agents are not crowded out; numbers are reported per agent.
- **The runner refuses to resume with a different binary,** because a swapped binary would quietly mix two versions in one table.

## Open questions / next steps

- Start only when Admino says `v0.1.1` is tagged; this PR is not merged before that, the tag is taken from main.
- On the laptop: run with the `v0.1.1` binary and check `testguard-version.txt` says 0.1.1.
- Unchecked: the speed on the laptop, and whether GitHub rate-limits 550 anonymous fetches (not seen in 8).
- Hints (later restoring commit, review comments) need the AIDev review tables; not built, only needed after the blind labels.

## Connections

- [[agent-round-1]], [[public-agent-work]], [[aidev]]
