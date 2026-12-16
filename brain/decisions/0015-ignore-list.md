---
title: "ADR 0015: the ignore list in testguard.toml"
type: decision
tags: [note, agent-safety, rust]
aliases: [ignore list, testguard.toml]
created: 2026-12-16
updated: 2026-12-16
source: "[[2026-12-16-ignore-list]]"
status: seed
---

# ADR 0015: the ignore list in testguard.toml

## Context

Some folders hold cheats on purpose. testguard's own `tests/fixtures/` is full of deleted
tests, new skips and nested `.github/workflows/` files, so running testguard on this repo
would block every PR on its own test data (a false block on [[blind-spots]]). Other repos have
the same thing in `testdata/`. They need a way to say "findings in here aren't about this
repo".

The danger is obvious: an ignore list is a mute button. If an agent can press it, it can
silence any finding. `testguard.toml` is already a protected file ([[0013-protected-file-rule]]),
so an edit to it is a finding, but that alone isn't enough: an agent could add the file and
put `"testguard.toml"` itself on the list.

## Decision

- **One key, `ignore`**: a list of paths from the repo root, each a file or a folder
  (`ignore = ["tests/fixtures"]`). A path matches itself and everything under it. No globs.
- **Read from the base, not the working tree.** testguard reads the `testguard.toml` of the
  merge base, the commit the change started from. An agent's edit to the list does nothing
  until a human has merged it, and the edit itself is a protected-file finding. Like a
  house rule that only counts once it's on the noticeboard, not when someone pencils it into
  their own copy.
- **Findings are dropped, files are still read.** Every rule still sees every file; only
  findings whose path is ignored are dropped at the end. So a skip helper in an ignored
  folder still counts against the tests outside it.
- **The config itself is never ignored.** A finding on `testguard.toml` always shows.
- **Anything unexpected blocks.** Invalid TOML, an unknown key (a typo like `ignored`), a
  value that isn't a list of strings, an empty entry (it would ignore the whole repo) or one
  with `.` or `..`: one finding, and nothing is ignored ([[0001-fail-closed]]).
- **Only the root `testguard.toml` is read.** A nested one does nothing (it's still a
  protected file like any other).
- **The base branch stays on the command line.** The roadmap planned to move it into
  `testguard.toml`; it isn't needed: the base must be known before the base's config can be
  read, and the command line already lives in the protected hook config.

Rust choices:

- **The `toml` crate**, without its writer. Hand-parsing TOML is easy to get subtly wrong, and
  a wrong parse here would decide what gets silenced. Its `Table` is like the
  `map[string]any` a Go TOML library gives you: walk it and check each value's type by hand.
- **`Result<Vec<String>, String>`** from `config::ignored`: like Go's `([]string, error)`, with
  the error as plain text because it only ends up in a finding.
- **`Vec::retain`** drops the ignored findings in place, like filtering a Go slice by hand
  with `s[:0]`.

## Why

Reading the base config is the one choice that keeps the mute button in human hands without
a new mechanism: the same review that merges code merges the list. Dropping findings instead
of files keeps cross-file rules (helpers, suites) whole.

## Consequences

- A change to the list takes effect only after it's merged. A human adding a path sees one
  more blocked run first: the PR that adds it, since the edit is a protected-file finding.
- A broken `testguard.toml` on the base blocks every run, including the PR that fixes it,
  until approvals (M3) exist or a human merges the fix past testguard.
- An entry that is too broad hides real findings under it. That is a human's choice, made in
  review; testguard can't tell test data from real tests.
- When the agent moves the base itself (commits on `main`), its config moves too. That gap is
  already on [[blind-spots]] for every rule.

## In an interview

testguard lets a repo mute findings in folders of test data through an ignore list, but it
reads that list from the commit the change started from, never from the agent's working copy.
So the agent can't mute anything: its edit to the list is itself a finding, and only counts
once a human merges it.

Related: [[0013-protected-file-rule]], [[0014-stop-hook]].
