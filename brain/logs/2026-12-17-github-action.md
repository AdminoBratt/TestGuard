---
title: 2026-12-17 GitHub Action
type: log
tags: [note, agent-safety]
date: 2026-12-17
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# 2026-12-17 GitHub Action

## Goal

M3's CI backstop: a GitHub Action that fails a PR that weakens tests, with a way for a human
to approve one finding there.

## What was done

- `action.yml`, a composite action. It builds testguard, reads `testguard approve <code>`
  comments from people with write access (no bots) into a throwaway store, and runs
  `testguard check origin/<base>`.
- `testguard check` prints each finding's approval code after the findings.
- A CLI test puts a code from `check`'s output into a store and sees that finding pass, the
  same path the Action takes.
- The README has the workflow to copy.
- Admino decided Python is the second language, and the plan stops there.

- Review fixes: the workflow runs on `pull_request_target` so a PR can't drop the step; the
  install runs in the action's folder so a PR's `rust-toolchain.toml` can't run its own `cargo`;
  commenters are checked for write permission, not `author_association`.

## Decisions (and why)

- [[0021-github-action]]: approval by PR comment, chosen by Admino on a decision card;
  testguard stays offline.
- [[0022-python-second-language]]: Go and Python only.

## Open questions / next steps

- A demo PR on this repo that adds the Action's workflow. Adding it is itself a protected-file
  finding, so the Action fails that PR until Admino comments the code: M3's "fails a demo PR".
- The PostToolUse warning on Edit and Write.
- Added later the same day: a fixer agent ticket on the roadmap (acts on findings, never
  judges), and a note that Admino needs a separate bot GitHub account for agents.
- Added later the same day: [[0023-block-and-warn]], two tiers, and every trade-off on
  [[blind-spots]] sorted into *Warn* (18) or *Else* (15); a block-and-warn ticket on the roadmap.
- After the pause lifted: the PreToolUse hook also guards the approvals file against Claude
  Code's file tools (Edit, Write, ...), a plain fix once `serde_json` was in.
- Later still: `.github/workflows/testguard.yml` runs the Action on this repo's own PRs. It
  starts on the PR after the one that adds it, which becomes the demo Admino approves by comment.
- The demo PR's first run ended in a GitHub "startup failure": since 2 December 2026 GitHub
  blocks `pull_request_target` in public repos unless an Actions policy allows it. Admino chose
  a policy that allows it for `testguard.yml` only (Settings → Actions → Policies), and the
  README now tells users the same. A startup failure can't be re-run; the next push starts it.

## Connections

- [[0021-github-action]]: the decision this session made
- [[roadmap]]: M3 and M5
