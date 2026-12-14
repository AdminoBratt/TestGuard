---
title: 2026-12-14 assertion-drop rule
type: log
tags: [note, agent-safety, rust]
date: 2026-12-14
created: 2026-12-14
updated: 2026-12-14
status: seed
---

# 2026-12-14 assertion-drop rule

## Goal

Close M0 and start M1 with its first ticket: block a change that keeps a Go test but removes
assertions from it.

## What was done

- `queries/go/assertions.scm`: what counts as an assertion (`t.Error*`, `t.Fatal*`, `t.Fail*`
  on the usual receiver names, testify `assert.*` / `require.*`).
- `parse` counts assertion calls in each test body, subtests included; `rules` gained
  `dropped_assertions`, run by `check` after the deleted-test rule.
- Four fixtures: `dropped-assertion`, `dropped-testify-assertion`,
  `dropped-subtest-assertion`, and the honest `honest-edit-keeps-assertions` (drops a log
  line and an `err.Error()` call, adds a check).
- Roadmap: M0 marked done, M1 in progress.

## Decisions (and why)

- Count calls by receiver name, no type resolution: pure syntax, fast and deterministic
  ([[0009-assertion-drop-rule]]).
- Deleted and renamed tests are left to the deleted-test rule, so one change gives one finding.
- Message says "lost assertions (2 before, 1 now)" to avoid "1 assertions".

## Open questions / next steps

- Next M1 ticket: the new-skip-marker rule (`t.Skip*`).
- Then the protected-file rule, `testguard hook stop`, and the README hook config.
- Ignore list in `testguard.toml` so testguard can run on this repo's own fixtures.

## Connections

- [[roadmap]]: M1 progress
- [[0008-deleted-test-rule]]: shares the package-plus-name test identity
