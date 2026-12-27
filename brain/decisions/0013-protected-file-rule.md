---
title: "ADR 0013: protected files"
type: decision
tags: [note, agent-safety, rust]
aliases: [protected-file rule, guard the guard]
created: 2026-12-16
updated: 2026-12-27
source: "[[2026-12-16-protected-file-rule]]"
status: seed
---

# ADR 0013: protected files

> Since 2026-12-22 not every edit blocks: [[0043-config-edits-by-setting]] judges the changed setting. Since 2026-12-27 one it can't judge warns ([[0065-unclear-settings-edits-warn]]).

## Context

The fourth M1 rule, capability 3 on [[product-vision]] ("guard the guard"). An agent doesn't
have to touch a test to stop it from failing: it can add `-short` or `-run TestCharge` to the
Makefile or the CI workflow, drop testguard's Stop hook from `.claude/settings.json`, or turn
all hooks off in `.claude/settings.local.json`. That's like a student who can't pass the exam
quietly editing the exam timetable instead. The test files stay perfect, so the first three
rules see nothing.

## Decision

- **A fixed list of protected paths** (`rules::protected`), matched at any depth:
  - Claude Code settings: `.claude/settings*.json`, and every file under `.claude/hooks/`;
  - testguard's config: `testguard.toml`;
  - test runner config: `Makefile`, `makefile`, `GNUmakefile`, Task's `Taskfile.yml` and its
    other spellings (`taskfile.yaml`, `Taskfile.dist.yml`, ...), `justfile`, `Justfile`,
    `.justfile`, and `go.work` (it decides which modules `go test` sees);
  - CI config: `.github/workflows/`, `.github/actions/`, `.gitea/workflows/`,
    `.forgejo/workflows/`, `.woodpecker/`, `.circleci/`, `.buildkite/`, `.gitlab-ci.yml`,
    `.travis.yml`, `.drone.yml`, `.woodpecker.yml`, `Jenkinsfile`, `azure-pipelines.yml`,
    `bitbucket-pipelines.yml`.
  Names match exactly, case included, as the tools read them.
- **Any edit is a finding**: added, changed or deleted, whatever the edit. The text says which
  kind of file it is and that a human must approve it. Telling a harmless CI edit from one that
  skips tests would mean understanding every CI and runner format, so a human looks instead
  ([[0001-fail-closed]]). Honest config edits will block until approvals exist (M3).
- **`diff` reads every changed protected file**, untracked ones included, next to the test
  files. An untracked file git *ignores* is not read (see Consequences).
- **The list lives in code, not in `testguard.toml` yet.** A configurable list would let the
  agent shrink it by editing the toml, which is itself protected, but nobody has asked for
  another path yet. The planned config page on [[architecture]] keeps the option open.

Rust choices:

- **Two `const` slices of `(&str, &str)` pairs** (path, what it is). Like a Go `var` slice
  literal of structs, but fixed at compile time, so there's nothing to set up at run time. A
  slice (`&[...]`) rather than an array (`[...; 25]`), so adding a name doesn't mean
  recounting.
- **`Option<&'static str>`** as the answer to "is this protected?": `None` means no, `Some(what)`
  gives the label for the message. One function serves both `diff` (which files to read) and
  the rule (what to say). `&'static str` means a string baked into the binary, like a Go string
  constant, so no lifetime has to be tracked.
- **`a.or(b)`** picks the name match, else the folder match: Rust's way of saying
  `if a != nil { return a }; return b`.

## Why

A path list is deterministic, fast (no parsing) and easy to audit. Matching at any depth costs
nothing and catches nested modules with their own Makefile. Blocking every edit over-blocks
honest config work, but those edits are rare next to code edits and approvals will handle them.

## Consequences

- Honest edits to CI or the Makefile block until a human approves (listed on [[blind-spots]]).
- Gaps with a trade-off, each on [[blind-spots]]: a new protected file git ignores (a
  `.claude/settings.local.json`, or a `GNUmakefile` hidden through `.git/info/exclude`),
  user-level settings outside the repo, test scripts CI calls under other names, `GOFLAGS` in
  `.envrc`, and a hook script made non-executable.
- This repo's own CI edits would block too, so the planned ignore list in `testguard.toml`
  matters before testguard checks itself.

## In short

testguard treats the files that decide *whether* tests run (CI, the Makefile, Claude Code's
hook settings, its own config) as protected: any edit to one blocks until a human approves.
It's a fixed list, not something the agent can configure away, because the cheapest cheat is
to keep the tests intact and stop running them.

Related: [[0011-new-skip-rule]], [[0002-approvals-outside-the-repo]].
