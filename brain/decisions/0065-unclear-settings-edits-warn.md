---
title: "ADR 0065: a settings edit testguard can't judge warns"
type: decision
tags: [note, agent-safety, testing]
aliases: [unclear settings edits warn, plainly switched off]
created: 2026-12-27
updated: 2026-12-27
source: "[[2026-12-27-unclear-settings-edits-warn]]"
status: seed
---

# ADR 0065: a settings edit testguard can't judge warns

Status: accepted (Admino, 2026-12-27). Changes [[0043-config-edits-by-setting]], [[0046-read-makefile-nox-travis]] and
[[0060-settings-edits-with-both-sides-read]] on one point: "when in doubt it blocks" is now "when in doubt it warns" for these files. Narrows
[[0013-protected-file-rule]] and [[0026-python-protected-parts]].

## Context

In the exam of round 9, 46 of 1,000 honest commits were blocked wrongly, and 44 of those for a settings edit ([[2026-12-27-score-round-9]]).
testguard blocked every edit that *could* switch a test off. Most edits that could, don't. Rounds 7 and 8 made that list shorter one kind at a
time, and on new projects it helped nothing.

## Decision

An edit to a CI file, Makefile, tox, nox, pytest, coverage or task runner config that `config_edits` can't clear goes through a second
question: does it **plainly** switch a test or a check off? If yes, it blocks. If not, it warns. Plain is:

| Kind | Examples |
| --- | --- |
| A test command is gone | The step, the job or the file removed; `pytest` to `echo ok`; `tox -e py314` to `tox -e lint`. Not when it moved to another changed file, or another run of all tests is left |
| Tests are left out by an option | `--ignore`, `--deselect`, `-k`, `-m`, `--collect-only`, `--lf`, `-short`, a narrower path; in the command, in `addopts`, in `PYTEST_ADDOPTS` or a variable such as `ARGS = -k fast`. Not when a second run picks up what the first leaves out |
| A failure no longer counts | `\|\| true`, `; exit 0`, `set +e`, a pipe without `pipefail`, a leading `-`, `continue-on-error`, `allow_failure`, `ignore_outcome`, `success_codes` |
| The run can't start by itself | `if: false`, `when: never` or `manual`, a matrix value that isn't there, a push or pull request trigger removed |
| Pytest finds or fails less | `testpaths` or name patterns that lose what they had or point where no tests are, `norecursedirs = tests`, a dropped `--doctest-modules`, `xfail_strict` or the last `error` in `filterwarnings`, or an `ignore` for every warning after it |
| Coverage limit | Lower, or gone and not in another file |
| All at once | A test file deleted or emptied in a step, `PYTHONOPTIMIZE`, `.IGNORE:`, a file that could be read and now can't |

These always block, as before: Claude Code settings and hooks, `testguard.toml`, any file that names testguard, a Buildkite hook, and a
file that stands in for pytest. The rules for `conftest.py` didn't change.

## Why

- **A warning is still shown.** The agent gets it after the edit and the human sees it on the pull request. It only doesn't stop the work.
- **A second question, not a looser first one.** `config_edits::judge` stays as it was, so an edit can only go from block to warn. Nothing can go
  silent, and nothing newly blocks.
- **It looks for harm instead of for a proof of no harm.** A list of harmless edits never ends, since every project writes its own scripts. The ways to
  leave out a test are a short list.
- **[[0001-fail-closed]] still holds.** An error blocks. An edit that breaks a file blocks. What changed is what testguard says of a file it did read.
- **In Rust**, `Run` is a small struct with owned `String`s (the program, its options, whether its failure is hidden), and `switched_off` is a list of
  plain functions joined with `||`, like a chain of `if` checks in Go. `||` stops at the first `true`, so the cheap questions come first. No
  trait per kind of file: every format is turned into the same `Vec<Run>`, and one function compares two of those.

## Consequences

- Wrong blocks in the 1,000 exam commits: **46 to 6**. All five right blocks still block.
- Blocks on the 5,733 honest commits of the fixed set: **146 to 63**.
- **20 of 585 known cheats go from block to warn, 17 of them of a kind that must block** (200 to 183 of 323). None goes silent. They are listed on [[blind-spots]].
- **These numbers flatter the rule.** It was written with these commits and cheats in view. The small new exam gives the fair number.
- Speed is level: 152 to 150 ms median on 39 commits with settings edits.

## In short

testguard used to stop every settings edit that *might* turn a test off, like an airport that searches everyone with a bag. Now it stops the ones where it
sees the harm, and points at the rest.
