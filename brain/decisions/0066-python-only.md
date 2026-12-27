---
title: "ADR 0066: testguard is Python only"
type: decision
tags: [note, agent-safety, testing]
aliases: [python only, go removed]
created: 2026-12-27
updated: 2026-12-27
source: "[[2026-12-27-remove-go]]"
status: seed
---

# ADR 0066: testguard is Python only

## Context

Go was the first language ([[0006-go-first]]) and Python the second ([[0022-python-second-language]]).
Since 2026-12-17 nearly all work went into Python, so Go had fewer rules, more known holes and no
score in the last exam's fixes. On 2026-12-27 I first chose to keep it in and call it experimental,
then to drop it completely.

## Decision

- Go is out: its rules, parser, vendored grammar, queries, fixtures, dataset and cheats.
- What Python shares stays. Tests of shared behaviour that happened to be written in Go are now
  written in Python, with the same expected results.
- **A project without a Python test is told so.** `testguard check` prints a warning, and the Stop
  hook shows the user one line (`systemMessage`, the field Claude Code shows to a person). Both
  still exit 0. Settings files are still checked there.
- The rules for shared CI files keep a few Go words, next to `cargo` and `npm`: `go` as a program
  that can run tests, and `gofmt`, `golangci-lint`, `staticcheck`, `go install` and
  `go mod download` as steps that run none. They read a Python project's CI file that also builds
  something in Go. Flags such as `-short` and `-run` are gone.

## Why

- A guard that half reads a language gives false comfort. One language done well is easier to
  trust, measure and explain.
- A silent pass in a Go project would look like "your tests are fine". Exit 1 would be wrong too:
  nothing was weakened, and testguard would block every change in a project it can't read.
- No `Language` trait (Rust's word for an interface, as in Go or C#): with one language there is
  nothing to swap.

## Consequences

- About 60 Go fixtures and the 60-case Go dataset are deleted. testguard's own check only warns
  about that pull request: the fixtures and datasets are on this repo's ignore list, and the rest
  are Rust tests, which it doesn't read. A reviewer has to look at those deletions.
- Python verdicts are the same before and after. The numbers are in the log.
- In a project with both Python tests and tests in another language, the other tests pass
  unchecked and without a message. It is on [[blind-spots]].
- Bringing Go back means starting from git history, before this decision's pull request.

## In short

testguard reads Python tests and nothing else, because one language done well beats two done
unevenly. In a project without Python tests it says that it checked none, instead of passing
in silence.
