---
title: AIDev
type: dataset
tags: [note, agent-safety, testing]
aliases: [aidev v5, agentic pull requests]
url: https://huggingface.co/datasets/hao-li/AIDev
publisher: Hao Li, Haoxiang Zhang, Ahmed E. Hassan (SAIL, Queen's University)
license: "CC-BY-4.0 for the dataset; the code and patches keep each source repository's licence"
size: "7,685,281 PRs in 961,168 repos; curated subset 361,296 PRs; pr_commit_details 12 GB"
format: Parquet
verdict: eval
use: real agent pull requests on real repos, to measure wrong blocks and misses, see public-agent-work
local_path: not downloaded (probe read tables over the network)
created: 2026-12-29
updated: 2026-12-29
status: seed
---

# AIDev

**Public pull requests written by six coding agents (Codex, Copilot, Claude Code, Cursor, Jules, Devin), with their files, patches, commits, reviews and comments.**

## What it is

Version 5, frozen at 2026-03-31. Agent PRs are found with GitHub search (branch prefix, bot account or the Claude Code footer). The small tables (`pull_request.parquet`, `repository.parquet`, `pr_commit_details.parquet`) cover the curated subset; `all_*` tables hold all 7.6 million PRs (`all_pull_request` is 6.7 GB). Older versions are git tags; v3 and v4 cut review threads at 30 items per PR.

## Schema

| Column | What it holds | Example |
| --- | --- | --- |
| `pull_request.id`, `agent`, `merged_at`, `repo_id` | the PR and who wrote it | `Claude_Code` |
| `repository.language`, `license`, `stars` | the repo | `Python`, `MIT` |
| `pr_commit_details.filename`, `status`, `additions`, `deletions`, `patch` | one row per file per commit | `tests/test_x.py`, `modified` |
| `pr_review_comments`, `pr_reviews`, `pr_comments` | the review | text |

## Size, format and licence

Probe on 2026-12-29: 63,712 Python PRs (Claude Code 31,495, Codex 14,135, Copilot 11,795, Devin 3,681, Cursor 2,026, Jules 580); 26,165 touch a Python test file (17,482 merged); 22,114 edit or remove an existing one; 5,114 shrink a test file (more lines removed than added). Python test PRs per month: 889 in 2025-08, 8,079 in 2026-03. Repo licences of those PRs: MIT 9,738, Apache-2.0 8,846, NOASSERTION 3,096, AGPL 1,115, GPL-3.0 979, BSD-3-Clause 793. Only permissive ones can become cases in the repo.

## Provenance and quality

Identification markers are strong for bot-opened PRs and weaker for local agent sessions that leave no trace. `Copilot` needs the author check, not the branch alone. Reported recall for the Claude Code footer: 99.8% on a 160k sample (their claim). Patches over GitHub's size limit are missing. Not yet spot-checked by hand.

## Fit for this project

The closest public stand-in for real use. Serves the evidence for wrong blocks and misses ([[product-vision]]). Plan: [[public-agent-work]].

## Verdict

- **Verdict:** eval
- **Use:** a sample first (400 Python PRs), split by repo and date; read cases move to tuning.
- **Why:** real, current, large, and written without testguard.

## How it enters the pipeline

`scripts/mining/agent_round.py pick` reads `pull_request`, `repository` and only four columns of `pr_commit_details` (about 250 MB, the `patch` column is never read) and writes the ranked sample; the PC fetches each PR and runs `testguard check` ([[agent-round-1]]). Raw data stays out of the repo; the sample file holds only ids, titles and commit hashes.

## Connections

- [[public-agent-work]]: the plan that uses it
- [[swe-bench-verified-submissions]]: the other agent-patch source
