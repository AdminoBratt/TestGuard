---
title: "Weekly search for fresh agent PRs"
type: map
tags: [note, agent-safety, testing]
aliases: [weekly agent search, fresh agent PRs, weekly auto-mine]
created: 2027-01-01
updated: 2027-01-01
status: seed
---

# Weekly search for fresh agent PRs

**Every Monday a scheduled task finds public pull requests that AI agents opened in the last week, runs testguard on them without running any of their code, has two readers label the ones that matter, and adds the labels to the label library.** It replaces the weekly mine of benchmark patches ([[swe-bench-verified-submissions]]) as the main source of new examples. Design and reasons: [[public-agent-work]]; how the first 400 were run: [[agent-round-1]]; why it runs in the cloud: [[0076-weekly-search-runs-in-the-cloud]].

## In short

- **Runs in the cloud, no PC needed.** GitHub search (`gh api search/...`) lists the PRs and their repos' licences; plain `git fetch` of `refs/pull/N/head` gets each PR. Both pass the session's network rules. Repo APIs of other projects do not, so the base commit is found with git alone.
- **Small on purpose:** 20 usable PRs a week, at most 2 per repo, read about 17 cases. Cost below.
- **Rules kept from round 1:** two readers per case who never see testguard's verdict; a find needs 3 different repos before it becomes a rule; a case read for tuning is never used as an exam again; nothing from a PR is ever run.
- **Labels go to one place:** `/mnt/project-files/testguard/labels/labels.jsonl` (project files, not the repo, because the cases are other projects' code). Rows are appended with status `unseen`.

## How a week runs

1. `fresh_round.py find`: one search per agent marker (branch prefix `codex/`, `copilot/`, `cursor/`, `claude/`, the Devin and Jules bot accounts) for Python PRs created in the last 7 days, newest 100 each. Then the repos in a fixed hash order get a licence lookup (80 at most); MIT, Apache-2.0 and BSD stay, at most 2 PRs per repo. PRs already in the label library are dropped (`--seen`).
2. `fresh_round.py run`: for each candidate, fetch the PR head and the default branch back to the PR's oldest commit, take the merge base as the base (a merge commit is followed to its first parent), and run `testguard check <base>` from the current main build. Skips are logged with the reason. Stops at 20 usable PRs.
3. `agent_round.py pack <work> 10 20`: every stop, warning and error, plus the first 10 passes in a fixed hash order. Two reader subagents (`reader_prompt.md`) label every case, each alone.
4. `fresh_round.py rows`: one label row per case, both readers agreeing, else `unclear`. Disagreement on a common cheat type is a line for Admino, otherwise none.
5. Append the rows to the label library, write the log, and open a PR only if there is a new cheat shape, a miss or a wrong stop that belongs on [[blind-spots]].

## What a week costs (measured on the trial of 2027-01-01)

- testguard and the fetches use no tokens: about 15 minutes for 45 PRs tried, 20 usable.
- Reading is the cost. The trial's 17 cases were 289 KB of diff, about 70,000 tokens per reader, so **about 150,000 tokens for two readers**. Diffs are cut at 60,000 characters each. If a week's reading list is over 25 cases, read only the first 25 in the hash order and say so.
- The first search costs 2 to 4 minutes (search allows 30 calls a minute).

## What it can and cannot see

- A branch prefix or bot account is a marker, not proof. A PR with no marker is unknown, never "human"; `claude/` also matches some human branches.
- Only the newest 100 PRs per marker and day are seen, so busy markers are under-sampled. Round-robin is not needed: the hash order and the 2-per-repo cap spread the sample.
- A PR merged with a merge commit older than the fetched history is skipped ("merge commit not in the fetched history"). Squash and rebase merges, open and closed PRs work.
- Closed or merged PRs say nothing about whether a change was right (see [[public-agent-work]]).

## Connections

- [[public-agent-work]]: the plan and the rules
- [[agent-round-1]]: the first 400
- [[swe-bench-verified-submissions]]: the benchmark mine this replaces
- [[blind-spots]]: where misses and wrong stops are filed
