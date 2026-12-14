---
title: 2026-12-14 tests per build
type: log
tags: [note, agent-safety, rust]
date: 2026-12-14
created: 2026-12-14
updated: 2026-12-14
status: seed
---

# 2026-12-14 tests per build

## Goal

Close the gap the PR 4 review found: two Go files in one folder can define the same test name
for different builds (Linux and Windows), so a cheat in one of them slipped past both rules.

## What was done

- `parse::build_constraints` reads a file's build constraints from its name suffix and its
  `//go:build` / `// +build` lines; every `Test` carries them.
- Both rules now identify a test by package + build constraints + name. A test that reappears
  under other constraints gets a "now builds under different constraints" finding.
- Five fixtures: `deleted-test-same-name-other-os`, `dropped-assertion-same-name-other-os`,
  `test-hidden-by-build-tag`, `test-moved-to-windows-only-file` (all four fail on the old
  code), and the honest `honest-edit-same-name-other-os`.

## Decisions (and why)

- Identity follows the compiler: package, build constraints, name ([[0010-tests-per-build]]).
- Constraints compared as text, no expression parser: equal text is surely the same build,
  anything else fails closed.
- No `cheating-diffs/` page: the case came from review, not a real agent session.

## Open questions / next steps

- Next M1 ticket is unchanged: the new-skip-marker rule.

## Connections

- [[0008-deleted-test-rule]] and [[0009-assertion-drop-rule]]: the rules this changes
- [[roadmap]]: M1 progress
