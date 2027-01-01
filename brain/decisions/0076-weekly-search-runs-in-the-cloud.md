---
title: "ADR 0076: The weekly agent-PR search runs in the cloud, with search and git only"
type: decision
tags: [note, agent-safety, testing]
aliases: [weekly search in the cloud]
created: 2027-01-01
updated: 2027-01-01
source: "[[2027-01-01-weekly-fresh-agent-prs]]"
status: seed
---

# ADR 0076: The weekly agent-PR search runs in the cloud, with search and git only

Status: accepted. Changes the open question in [[public-agent-work]] (on his PC or in CI).

## Context

The benchmark mine thins out, and [[public-agent-work]] wanted fresh public agent PRs instead, but assumed the cloud could not reach other repositories, so a weekly run would need Admino's PC. In the cloud session, GitHub's search API works for any public PR and `git fetch` of a public `refs/pull/N/head` works, while the repo API of another project (pull details, commit lists) is refused.

## Decision

`scripts/mining/fresh_round.py` lists PRs and licences with `gh api search/...`, and gets each PR and its base with git only. The scheduled task "Weekly auto-mine" runs it in a normal cloud session; the PC is not needed. Plain Python with the standard library, reusing `agent_round.py` for the run, the reading list and the numbers (one `fetch` argument added to `run_one`).

## Why

- No PC means it runs when Admino's laptop is off.
- Git alone cannot be rate-limited into silence the way unauthenticated REST calls are (60 an hour).
- The base is the merge base of the PR head and the base branch, found within the fetched history, so a PR whose fork point is too old is skipped, never guessed.

## Consequences

- PRs that cannot be placed are skipped and counted, so the sample leans to young, short-lived branches.
- Labels go to the project-files label library, not the repo.

## In short

The weekly search needs only GitHub search and `git fetch`, so it runs in the cloud. Skips are logged, never guessed.
