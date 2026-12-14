---
title: 2026-12-14 cross-package helpers
type: log
tags: [note, agent-safety, rust]
date: 2026-12-14
created: 2026-12-14
updated: 2026-12-14
status: seed
---

# 2026-12-14 cross-package helpers

## Goal

Close the last trade-off-free blind spot from [[2026-12-14-new-skip-rule]]: a test that skips
through a helper in another package of the module, or a helper edited to skip while no test
file changed.

## What was done

- `diff` reads go.mod files, every Go file in the changed tests' folders, the module packages
  that testing code imports, and, for a changed helper, the test folders that import it.
- `check` resolves helper calls across packages (`folder::name`) and follows them until nothing
  new turns up.
- Fixtures `skip-helper-in-other-package` (aliased import, a folder whose package name differs,
  a helper chain across two packages, a helper that never skips) and `helper-starts-skipping`;
  a CLI test for both through a real git repo; unit tests for go.mod parsing and import paths.
- Review found that a helper changed two packages away from the test wasn't found (only test
  files were searched for importers). The search now climbs through helper packages; fixture
  `helper-changed-two-packages-away` and a CLI test.

## Decisions (and why)

- Follow only files that import `"testing"` ([[0012-follow-helpers-across-the-module]]): a
  helper that can skip needs a test handle, and this keeps a check from reading the module.
- Don't read other modules: the module cache differs per machine, which would break "same
  diff, same verdict". Logged on [[blind-spots]].

## Open questions / next steps

- Next M1 ticket: the protected-file rule, then `testguard hook stop`.

## Connections

- [[0011-new-skip-rule]]: the skip helpers this extends
- [[blind-spots]]: the rows this moved to "Fixed"
