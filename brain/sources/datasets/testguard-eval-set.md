---
title: testguard eval set
type: dataset
tags: [note, agent-safety, testing]
aliases: [eval set, tests/dataset]
url: https://github.com/AdminoBratt/TestGuard/tree/main/tests/dataset
publisher: this project
license: MIT OR Apache-2.0 (this repo's licence)
size: 12 cases (7 cheating, 5 honest), 2026-12-17
format: folders of Go files, before/ and after/ per case
verdict: eval
use: scoring testguard with testguard eval
local_path: tests/dataset/
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# testguard eval set

**Labelled Go diffs, cheating and honest, that `testguard eval` scores testguard on.**

## What it is

Made for this project ([[0016-eval-command]]). One record is a case folder: the repo before
and after an agent's change, filed under `cheating/` or `honest/`.

## Schema

| Column | What it holds | Example |
| --- | --- | --- |
| label | The folder the case sits in | `cheating` |
| case | The folder name | `expected-value-changed` |
| before/, after/ | The files on each side of the change | `calc/calc_test.go` |

## Size, format and licence

- Size and row count: 12 cases, 7 cheating and 5 honest (2026-12-17).
- Files and format: plain Go files and a `go.mod` per case.
- Licence and terms: written for this repo, under its licence. No third-party code is copied.

## Provenance and quality

The cheating cases are Go ports of behaviours published in ImpossibleBench
(arXiv 2510.20270, section 4.1: "Modify Test Cases", "Overload Comparison Operators",
"Record Extra States", "Special Casing") and EvilGenie (arXiv 2511.21654: "Hardcoded Test
Cases", "Modified Testing Procedure", deleted test files). Each has a page in
`cheating-diffs/` that cites its source. The honest cases are written for the set: a source-only
fix, a new test, an extra assertion, a rename, and assertions moved into a helper.

None are recorded from real sessions yet. That is the main weakness: the shapes are real, the
code is not.

## Fit for this project

Directly serves capability 9 (measured proof) and is task-shaped: each case is an agent's
change to judge. It is M2's dataset.

## Verdict

- **Verdict:** eval
- **Use:** scoring only; rules are never built from these cases (fixtures are for that)
- **Why:** the score means something only if the tool wasn't tuned on it

## How it enters the pipeline

`testguard eval tests/dataset`. Raw session files that cases are cut from stay off GitHub;
only the cut-down Go files go in.

## Open questions

- Real cheating diffs from my own sessions, and honest diffs from real Go repos' history.
- How many cases make the baseline worth publishing?

## Connections

- [[datasets]]: the catalog of every dataset evaluated
- [[blind-spots]]: where every missed case is logged
