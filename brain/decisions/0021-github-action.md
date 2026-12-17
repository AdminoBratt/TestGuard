---
title: "ADR 0021: the GitHub Action, approvals by PR comment"
type: decision
tags: [note, agent-safety]
aliases: [github action, ci approvals, approve by comment]
created: 2026-12-17
updated: 2026-12-17
source: "[[2026-12-17-github-action]]"
status: seed
---

# ADR 0021: the GitHub Action, approvals by PR comment

## Context

CI is the backstop the agent can't touch ([[architecture]]). But a person's local approvals
([[0020-approvals]]) live on their machine, and CI can't read them. So CI needs its own way
to accept a test change a human meant. [[0002-approvals-outside-the-repo]] left this open. On
2026-12-17 Admino chose, on a decision card, a PR comment with the finding's code, over a PR
label (every finding at once) or no approvals in CI.

## Decision

- **`action.yml` at the repo root** is a composite action (a list of shell steps that GitHub
  runs in the user's job). It builds testguard with `cargo install` from the action's own
  checkout, so the version is whatever ref the user pins.
- **`testguard check` prints each finding's code** after the findings, as
  `testguard approve <code>`. The code is the approval key from [[0020-approvals]]: git's hash
  of the finding plus the whole diff.
- **The Action reads the PR's comments with `gh api`**. It keeps `testguard approve <code>`
  lines from people (not bots) whose permission on the repo is admin, maintain or write,
  checked per commenter (`collaborators/<login>/permission`; a failed lookup fails the job),
  and writes those codes into a store in the runner's temp folder. `author_association`
  isn't enough: an org `MEMBER` or a `COLLABORATOR` can have read access only (PR 18 review).
- **The workflow runs on `pull_request_target`**, which runs the base branch's copy of the
  workflow, and checks out the PR's head commit with `persist-credentials: false` and read-only
  permissions. On `pull_request` the PR's own copy runs, so a PR could drop the testguard step
  and the check would still go green (PR 18 review). That trigger is only safe because nothing
  from the PR runs: testguard reads its files as text.
  Since 2 December 2026 GitHub blocks this trigger in public repos unless an Actions policy
  allows it. Admino chose (2026-12-17, decision card) a policy that allows it for
  `.github/workflows/testguard.yml` only, over a rebuild on `pull_request` plus `workflow_run`,
  which needs more code and a write token to report on the PR; the README tells users the same.
- **The install step runs in the action's own folder.** rustup obeys the working folder's
  `rust-toolchain.toml`, and its `path =` key could point at a `cargo` the PR ships (reproduced
  in PR 18's review). From the action's folder, its own pinned toolchain is used.
- The check must be a required status check, or a red run is only advice. It then runs
  `testguard check origin/<base>` with `XDG_DATA_HOME` pointing there.
- **testguard itself stays offline.** The network call is the Action's shell step. The CLI
  only sees a store file, as on a laptop, so no new code path in testguard decides anything.
- After commenting, the human re-runs the job. There's no `issue_comment` trigger: that runs
  from the default branch's workflow, which adds a second path to get right.

## Why

- A code covers one exact finding and diff, the same promise as the local approval: a new push
  gives new codes, so an agent can't slip a second weakening in under an approval.
- Comments from people with write access are already GitHub's notion of who may decide. A
  label would approve every finding on the PR at once.
- Reusing the store file keeps one approval mechanism with two ways to fill it.

## Consequences

- A change on the base branch to a file the PR touches also changes the code, since the
  merge base moves. It's rare, and the human approves again.
- **An agent holding the human's GitHub token can post the comment itself.** That's this
  project's setup: sessions post as Admino. It's logged on [[blind-spots]]. The fix, requiring
  a different account than the agent's, needs the agent to have its own account.
- The first run builds testguard (a minute or two). A release binary download would be faster,
  but that waits until there are releases.
- Linux and macOS runners only: the steps are bash.
- This repo runs the Action on its own PRs (`.github/workflows/testguard.yml`), pinned to a
  merged commit of this repo; bumping the pin is a protected-file edit a human approves.
  semgrep's `pull-request-target-code-checkout` rule flags its checkout of the PR head; Admino
  chose (2026-12-17) to suppress that one rule on that one line, since nothing from the PR runs.
  Any future step in that job that builds or runs the PR's code would make this a real hole
  (it would run with the base repo's token), so it must never get one. Because `pull_request_target` runs the base branch's copy, the
  workflow does nothing on the PR that adds it; it starts on the next one.

## In an interview

The CLI stays a pure, offline function of the repo. The Action is the only part that talks to
GitHub: it turns maintainers' comments into the same approval file a laptop has. Each approval
names one exact finding in one exact diff.

Related: [[0020-approvals]], [[0002-approvals-outside-the-repo]], [[roadmap]].
