---
title: "ADR 0006: Go is the first language"
type: decision
tags: [note, agent-safety, testing]
aliases: [go first]
created: 2026-12-14
updated: 2026-12-27
source: "[[2026-12-14-set-up-project]]"
status: seed
---

# ADR 0006: Go is the first language

> Replaced on 2026-12-27 by [[0066-python-only]]: Go was removed, testguard reads Python only.

## Context

v0.1 supports one language. The candidates were Go and C# with xUnit, both languages I know.

## Decision

Go first.

## Why

- **One fixed test convention.** Tests live in `*_test.go` and are `func TestX(t *testing.T)`,
  so finding test files is a filename check, with no project config to read.
- **Skips are explicit calls**: `t.Skip`, `t.Skipf`, `t.SkipNow`.
- **More public material.** More open-source agent-written Go to mine for cheating diffs.

## Consequences

- Assertions are fuzzier than C#'s `Assert.*`: Go checks are often `if got != want {
  t.Errorf(...) }`. The MVP counts `t.Error*`, `t.Fatal*`, `t.Fail*` and testify
  `assert.*`/`require.*` calls, and the M2 dataset will show the misses.
- The second language in M5 is Python, chosen 2026-12-17 ([[0022-python-second-language]]); C#
  and TypeScript are out of the plan.

## In short

Go's test convention is fixed by the toolchain, which made it the cheapest language to get
right first; the fuzzy part, counting assertions, is measured rather than assumed.

Related: [[0003-tree-sitter-queries-in-scm]], [[product-vision]].
