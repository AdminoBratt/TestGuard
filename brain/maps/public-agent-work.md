---
title: "Learning from public agent work"
type: map
tags: [note, agent-safety, testing]
aliases: [public agent PRs, mining agent pull requests, no-users plan]
created: 2026-12-29
updated: 2026-12-29
status: seed
---

# Learning from public agent work

**The plan for improving testguard from real pull requests that AI agents wrote in public, so it can keep learning with zero users.** A design to react to, not built yet. Asked by Admino on 2026-12-29 ("if after release we don't get any users, we can't make testguard better because we don't have the numbers"); the release comes first. Probe numbers are from [[2026-12-29-public-agent-work-design]].

## In short

- The best source is [[aidev]]: 7.6 million agent PRs, 63,712 of them in Python repos, 26,165 of those touching a test file, 22,114 editing or deleting an existing one. It is a frozen snapshot (March 2026), so a live search with the same queries keeps it fresh.
- The weekly mine ([[swe-bench-verified-submissions]]) reads benchmark patches, which thin out. Real PRs are a different and much bigger pool, and they are the closest thing to real use.
- Merged, reverted and reviewer comments are hints for what to read first, **not labels**: a weakened test that got merged mostly means nobody looked. A label still comes from someone reading.
- Exam data is split by repository and by date, and a case that has been read for tuning never goes back to the exam.
- First step (approved, after the release): 400 PRs on Admino's PC, about a day of work, nearly no tokens until the reading. The round ran on 2026-12-31: [[agent-round-1]], [[2026-12-31-agent-round-1-results]].

## What exists (checked 2026-12-29)

| Source | What it is | Fresh? | Python test PRs | Licence and limits |
| --- | --- | --- | --- | --- |
| [[aidev]] v5 on Hugging Face | PRs by Codex, Copilot, Claude Code, Cursor, Jules, Devin; files, patches, reviews, comments | Frozen at 2026-03-31; versions come every few months | 26,165 (curated subset of 361,296 PRs from 25,402 repos) | Metadata CC-BY-4.0, the code keeps each repo's licence. Reachable from the cloud. Anonymous API gets rate-limited (429 after about 500 calls in 5 minutes); `pr_commit_details` with all patches is 12 GB |
| GitHub search, same queries AIDev used | `head:codex/`, `head:copilot/`, `head:cursor/`, bot authors, Claude Code footer text | Live | grows: 889 Python test PRs in August 2025, 8,079 in March 2026 | Search returns at most 1,000 results per query, so split by day. Needs a token. This session's GitHub access covers only this repo, so it runs on Admino's PC or in the repo's own CI |
| GH Archive (hourly dumps of public GitHub events) | Branch names and PR text, no diffs | Hourly | not counted | Not checked here; free to download as far as I know |
| Agent trajectory sets on Hugging Face (Nemotron SWE, SWE-Hero, OpenSWE and others) | Agent runs on benchmark-style tasks | Months | not counted | Licences not checked. Same kind of data as the weekly mine, so lower priority |
| Weekly mine (exists) | New SWE-bench submissions | Weekly, thinning | n/a | **Paused** on 2026-12-29 (was due 2027-01-04) until the first round is done |

Older notes said AIDev "needs the home PC" because it was thought blocked from the cloud. Hugging Face is reachable here, so the tables can be read here. What the cloud cannot do is **clone the repos** to get whole files (testguard needs the file before and after, not only the hunks), because its GitHub access covers only this repo. That step runs on Admino's PC or in CI.

## Telling agent PRs from human ones

- AIDev's own markers are close to certain for bot-opened PRs: a branch prefix (`codex/`, `copilot/`, `cursor/`), a bot account (Devin, Jules), or the Claude Code footer. Their check of the footer found 99.8% recall on a 160k sample (their claim, not ours).
- Misses are the real risk: a human who deletes the footer, or an agent that commits locally and leaves no trace, looks human. Nobody has measured how many. So "no marker" means **unknown**, never "human".
- Style-based detection is weak. A paper that guesses the agent from writing style gets 97% F1 overall but only 57% recall for Claude Code, and never tested human PRs ([arXiv 2601.17406](https://arxiv.org/html/2601.17406v1)). Not worth building.
- It matters less than it seems: testguard's verdict does not depend on who wrote the diff. Authorship is only a column to split results by. The human baseline is the 36,000 honest commits we already have.
- Claude Code PRs are a person working with an agent, so some edits are the person's. Count them as agent work with that caveat.

## What one PR can teach

Run `testguard check` on base to head for each PR, then:

| Outcome | What we learn | Next step |
| --- | --- | --- |
| Blocked or warned, diff really weaker | A catch. Evidence for the numbers | Count it, keep a case only if the type is new |
| Blocked or warned, diff honest | A wrong block, the number that matters most | Ranked fix list, as on [[blind-spots]] |
| Passed, diff really weaker | A miss. The most valuable find | Blind-spot row, fixture, maybe a rule |
| Passed, diff honest | Nothing | Counted as the honest baseline |

Hints that help pick what to read, from the AIDev tables (reviews, comments, commits):

- **A later commit in the same PR puts the test back.** Probably the strongest hint that something was caught.
- **A reviewer comment about a removed, skipped or loosened test** (`pr_review_comments`).
- **A closed, unmerged PR**, or a later PR titled "Revert" that names it.
- **Merged with no comment at all** only says nobody objected. It proves nothing either way.

These sort the reading list. They can be wrong in both directions, so none of them is used as a label, and none is used to tune a rule on its own. Two readers label, as the weekly mine already does, and Admino sees only disagreements on a common cheat type.

## From a find to a better rule without overfitting

1. **One find is a case, not a rule.** A rule needs the same shape in at least 3 repos, or it stays a blind-spot row (Admino's bar).
2. **Split by repository, then by date.** Hash the repo name: half the repos are for tuning, half are the exam. On top of that, everything created after the day the exam is frozen (from the live search) is newer than anything we tuned on. The exam is never read case by case while tuning.
3. **Write the prediction first.** Before running a batch, write down how many blocks and misses we expect. A surprise is the signal.
4. **A read case is spent.** Reading an exam case moves it to tuning for good. The next exam is fresh PRs.
5. **A fix has to pass the honest bar.** The existing rule holds ([[improvement-loop]]): no more honest commits newly pinged than the budget, scored on the held-out sets, with the 5,733 honest commits as the check against false blocks.
6. **Count per repo, not per PR.** One agent that does the same thing in 200 PRs of one repo is one case.

## Cost and time

- Tables, counts and sampling: free and done in minutes (this session's probe took about 15 minutes of mostly downloading).
- Patches: the `patch` column is the bulk of a 12 GB file. Take a sample of the PRs and fetch only those; a full download is possible but not needed to start. Untested here.
- Cloning: a partial clone per repo (`--filter=blob:none`), 150 repos for the first sample. Runs on Admino's PC, free.
- testguard itself uses no tokens (it is deterministic). Tokens go to **reading**: roughly 3,000 to 6,000 per case by the weekly mine's experience (an estimate), so 300 cases is about 1 to 2 million tokens. Read only what testguard blocked or warned on, plus a random 100 of the passes to find misses.

## A small first step

1. Sample 400 Python PRs that edit an existing test file: all six agents, merged and not, at most 3 per repo, MIT, Apache-2.0 or BSD repos only (the rest cannot go into the repo, the same rule as for GPL cases).
2. On Admino's PC, partial-clone each repo, fetch `refs/pull/N/head`, run `testguard check <base>..<head>` and write a table: verdict, reasons, agent, merged, hints.
3. Read every block and warn and 100 random passes, first with the hints, then blind to them. The blind-versus-hinted difference says how good the hints are.
4. Report: wrong blocks per 1,000 PRs, misses per 1,000, how that compares with the honest commits, new cheat shapes. Fix nothing in the same step.

Success is a number we did not have: how often testguard is wrong on real agent PRs, from people who never asked for it.

## What this cannot tell us

- Whether strangers find testguard useful, or understand the message. Three to five real users still beat any data here.
- What an agent does when testguard blocks it. The PRs were written without testguard, so they show what agents do, not how they react ([[2026-12-28-real-agents-pilot]] covers that).
- Whether PRs in public are typical. Public agent PRs are skewed to repos that accept them, and a cheat that gets caught before the PR never appears.

## Decided by Admino (2026-12-29)

- **Yes to the first round**: the 400 PRs above, on his PC, **after the release**. Not started.
- **The weekly live search is built, not yet on (2027-01-01):** [[fresh-agent-prs]], runs in the cloud ([[0076-weekly-search-runs-in-the-cloud]]). Earlier text in this page: **not decided.** The weekly mine ([[swe-bench-verified-submissions]]) is **paused** until the first round is done; he decides about weekly runs, on his PC or in the repo's CI, after reading its results.
- **3 projects before a rule**: a find becomes a rule only when it shows up in 3 different repos. One find stays a known gap on [[blind-spots]]. Lower it if too few finds reach 3.

## Connections

- [[aidev]]: the main source
- [[swe-bench-verified-submissions]]: the existing weekly mine
- [[improvement-loop]]: how a find becomes a fix
- [[blind-spots]]: where misses are filed
- [[datasets]]: the catalog
