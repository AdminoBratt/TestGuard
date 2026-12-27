---
title: "ADR 0012: follow helpers across the module"
type: decision
tags: [note, agent-safety, rust]
aliases: [cross-package helpers, go.mod helpers]
created: 2026-12-14
updated: 2026-12-27
source: "[[2026-12-14-cross-package-helpers]]"
status: seed
---

# ADR 0012: follow helpers across the module

> Go was removed on 2026-12-27 ([[0066-python-only]]), and this with it. Python helpers are followed per [[0044-checks-in-helpers]].

## Context

[[0011-new-skip-rule]] counts a call to a helper that skips (`needsDB(t)`) as a skip, but
only for helpers in test files of the same folder, or named like a skip. A shared helper
package (`testutil.NeedsDocker(t)`) was a blind spot on [[blind-spots]], with a fix that
has no trade-off: read that package too. Worse, an agent could edit only the helper to skip,
change no test file, and testguard wouldn't even run.

## Decision

- **`go.mod` says where packages are.** Its `module example.com/shop` line maps an import
  path like `example.com/shop/testutil` to the folder `testutil/`, the way a street address
  maps to a house. Nested modules work: the longest matching module path wins.
- **`diff` reads more context**, every file with both versions (unchanged ones have the same
  text on both sides):
  - every Go file (test or not) in each changed test file's folder;
  - the go.mod files above those folders;
  - the folders that **testing code** (a file that imports `"testing"`) imports from the
    module, followed from there in the same way;
  - when a non-test file that imports `"testing"` changed (a helper), its folder and every
    folder that imports it, found with `git grep` for its quoted import path, climbing
    through importers that are helpers themselves, so a test two packages away is found.
- **`check` resolves each helper call** to `folder::name`: a plain call stays in its folder;
  `pkg.Name(...)` goes to the folder its import points to, matched by the import's alias or
  the package clause there (a folder `internal/testhelp` can hold `package testutil`).
  Calls into other modules aren't followed.
- Only files that import `"testing"` are followed, so a check never reads the whole module:
  production packages a test imports are read once and stop there.

Rust choices:

- **`Callee { package: Option<String>, name: String }`**: a small struct instead of a tuple,
  so `callee.package` reads as what it is. `Option` is Go's "maybe nil", checked by the compiler.
- **`load_go_mod` returns `Option<Result<ChangedFile, String>>`**: `None` means "no go.mod
  here", `Some(Err)` means "there is one and reading it failed", which still blocks
  ([[0001-fail-closed]]). Two different "no"s that Go would fold into one `err`.
- **`git grep` gets its own runner**, because it exits 1 for "no match", which the shared
  `git()` helper would treat as a failure.

## Why

It closes the last trade-off-free row on [[blind-spots]] about helpers. Following only
testing code keeps the extra reading small; resolving through go.mod is plain string work,
so the same diff still gives the same verdict on every machine.

## Consequences

- A check reads more files: the changed tests' folders plus the helper packages. Still one
  git call per changed file; unchanged files are read straight from disk.
- Helpers in other modules (dependencies) aren't followed: reading them would depend on the
  machine's module cache, so two machines could disagree. Logged on [[blind-spots]].
- A helper that takes an interface and lives in a file without `import "testing"` isn't
  followed. Logged on [[blind-spots]].

## In short

testguard follows a test's helper calls through the whole Go module, using go.mod to find
packages, and only through files that use the testing package, so it stays fast. If an agent
edits a shared helper to skip, testguard finds every test that imports it and blocks.
