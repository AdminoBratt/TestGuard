---
title: 2026-12-14 M1 rules session
type: log
tags: [note, agent-safety]
date: 2026-12-14
created: 2026-12-14
updated: 2026-12-14
status: seed
---

# 2026-12-14 M1 rules session

## Goal

The day's work session as a whole: finish M0 and build M1's test-weakening rules for Go,
ticket by ticket, each through a review before it merges.

## What was done

- PR 3: the fixture harness and the deleted-test rule; M0 done
  ([[2026-12-14-fixture-harness-deleted-test]]).
- PR 4: the assertion-drop rule ([[2026-12-14-assertion-drop-rule]]).
- PR 5: tests identified by package + build constraints + name
  ([[2026-12-14-tests-per-build]]).
- PR 6: the new-skip and TestMain rules, and a round of blind-spot fixes: test handles by
  type, testify in every style, suites, early returns, unconditional skips, Example output,
  build labels compared as builds ([[2026-12-14-new-skip-rule]]).
- PR 7: skip helpers followed across the module through go.mod
  ([[2026-12-14-cross-package-helpers]]).
- PRs 3-5 were reviewed and merged by hand. From PR 6 on, a separate reviewer session reviews
  each PR, has its blind spots fixed in the same PR (PRs 6 and 7 each came back once), and
  squash-merges it when the review is clean and CI is green. GitHub's auto-merge can't be
  turned on for a PR that is already mergeable, so the reviewer merges directly.

## Decisions (and why)

- The blind-spot rule (now in `CLAUDE.md` and [[working-preferences]]): log every blind spot
  on [[blind-spots]] the moment it's found; fix it in the same PR when the fix opens no new
  blind spot or false block; otherwise write the fix and its trade-off there. Gaps get closed
  while the context is fresh instead of parked for later.
- From PR 6 on, a reviewer session reviews and merges, not me; it squash-merges directly when
  the PR is already mergeable, since GitHub won't turn on auto-merge then.
- A blind spot is a weakening change that passes with no finding; a false block is an honest
  change that gets blocked. Fixes are judged against both.

## Open questions / next steps

- Next M1 ticket: the protected-file rule (edits to `.claude/settings*.json`, `testguard.toml`,
  test-runner config and CI are findings), then `testguard hook stop`.
- Open rows on [[blind-spots]] wait for the M2 dataset to weigh their trade-offs.

## Connections

- [[roadmap]]: M1 status
- [[project-hub]]: the decisions above
