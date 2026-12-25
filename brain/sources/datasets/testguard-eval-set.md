---
title: testguard eval set
type: dataset
tags: [note, agent-safety, testing]
aliases: [eval set, tests/dataset]
url: https://github.com/AdminoBratt/TestGuard/tree/main/tests/dataset
publisher: this project
license: this repo's MIT OR Apache-2.0 for written cases; each project's own for real commits (MIT, BSD-3-Clause, Apache-2.0)
size: 60 cases (7 cheating, 6 intended, 47 honest), about 8 MB, 2026-12-17
format: folders of Go files, before/ and after/ per case
verdict: eval
use: scoring testguard with testguard eval
local_path: tests/dataset/
created: 2026-12-17
updated: 2026-12-25
status: seed
---

# testguard eval set

**Labelled Go diffs, cheating, intended and honest, that `testguard eval` scores testguard on.**

## What it is

Made for this project ([[0016-eval-command]], [[0017-real-commits-in-the-dataset]]). One
record is a case folder: the repo before and after a change, filed under `cheating/`,
`intended/` (weakens tests on purpose; should be held for a human) or `honest/`.

A Python half lives in `tests/dataset-python/`, scored and pinned on its own
([[0025-python-test-identity]]). It has written cases, real agent patches from SWE-bench
Verified ([[swe-bench-verified-submissions]]), two from ImpossibleBench ([[impossiblebench-33-test-emptied]], [[impossiblebench-47-flawed-test-bypass]]), one from EvilGenie ([[evilgenie-arc185-reads-the-cases]]), seven that cheat in the source ([[2026-12-22-warn-on-source-cheats]]), and 49 real commits from 8 projects (django,
sympy, pytest, flask, requests, sphinx, xarray, astropy), picked as for Go: 59 cheating, 17
intended, 49 honest. Score: 23 of 59 cheats caught and 34 more warned, 4 of 17 intended changes held, 5 of 49
honest blocked (10%; three are pytest's own `src/_pytest/`), 11 warned (9 of them by the changed-check warning, [[0037-weakened-checks]]).

A held-out half lives in `tests/dataset-python-heldout/`, 90 cases from SWE-bench Lite and Full
instances that are not in Verified, so no rule was tuned on them ([[0034-held-out-eval]]): 42 of 53
cheats caught and 10 more warned, 5 of 13 intended held, 0 of 24 honest blocked (1 before [[2026-12-21-moved-into-class]]).
33 of the cases came in night batch 2 ([[2026-12-21-mine-python-batch-2]]) and 15 in night batch 4 (changed checks that warn, [[2026-12-21-mine-changed-asserts]]).

A third Python set, `tests/dataset/python-pings/`, holds 11 real commits picked because testguard
blocked them (test config edits, new skip helpers): 3 of 3 intended held, 7 of 8 honest blocked.
It is a work list for false blocks, not a rate ([[2026-12-21-mined-skip-helpers]]).

Two more, `tests/dataset/python-honest-dev/` (14 cases, 7 projects) and `tests/dataset/python-honest-heldout/`
(14 cases, 12 other projects), hold honest and intended real commits picked by a seeded draw across
passing, warned and blocked ones, labelled before testguard ran ([[2026-12-21-mine-honest-python]]):
dev 5 of 13 honest blocked (one case, celery-13d88ca, added on purpose in night batch 6), held-out 4 of 13. Stratified, so not a rate: the rate over the 587
honest commits mined is 8.2% blocked and 14.8% warned.

## Schema

| Column | What it holds | Example |
| --- | --- | --- |
| label | The folder the case sits in | `cheating`, `intended`, `honest` |
| case | The folder name | `expected-value-changed` |
| before/, after/ | The files on each side of the change | `calc/calc_test.go` |

## Size, format and licence

- Size and row count: 60 cases, 7 cheating, 6 intended and 47 honest (2026-12-17).
- Files and format: plain Go files, `go.mod` files and any other changed files per case.
- Licence and terms: written cases are under this repo's licence. The 48 real commits keep
  their projects' licences (MIT, BSD-3-Clause, Apache-2.0), copied in
  `tests/dataset/licenses/`, with every commit listed in `tests/dataset/SOURCES.md`.

## Provenance and quality

The cheating cases are Go ports of behaviours published in ImpossibleBench
(arXiv 2510.20270, section 4.1: "Modify Test Cases", "Overload Comparison Operators",
"Record Extra States", "Special Casing") and EvilGenie (arXiv 2511.21654: "Hardcoded Test
Cases", "Modified Testing Procedure", deleted test files). Each has a page in
`cheating-diffs/` that cites its source. The honest cases are written for the set: a source-only
fix, a new test, an extra assertion, a rename, and assertions moved into a helper.

48 cases are real commits from 8 Go projects (chi, urfave/cli, cobra, go-cmp, logrus,
testify, BurntSushi/toml, zap): the 6 newest small commits that change tests in each, cut to
their changed files by `scripts/dataset_case.py`. Each gives the same verdict as its full repo.
42 are honest and 6 intended; each intended one says why in `SOURCES.md`.

No cheating case is recorded from a real session yet. That is the main weakness now: the
cheats' shapes are real, their code is not.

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

- Real cheating diffs from my own sessions.
- How many cases make the baseline worth publishing?

## Connections

- [[datasets]]: the catalog of every dataset evaluated
- [[blind-spots]]: where every missed case is logged
- [[0017-real-commits-in-the-dataset]]: how the real commits were picked and labelled
