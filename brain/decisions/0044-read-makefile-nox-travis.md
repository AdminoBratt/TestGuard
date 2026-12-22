---
title: "ADR 0044: a reader each for Makefile, noxfile and Travis edits"
type: decision
tags: [note, agent-safety, testing]
aliases: [Makefile reader, Travis reader, nox reader]
created: 2026-12-22
updated: 2026-12-22
source: "[[2026-12-22-makefile-nox-travis]]"
status: seed
---

# ADR 0044: a reader each for Makefile, noxfile and Travis edits

Status: accepted. Extends [[0043-config-edits-by-setting]] to the three formats it left out.

## Context

After [[0043-config-edits-by-setting]], 576 of 2,287 honest config commits still blocked, 148 of
them only because of a `.travis.yml` (66), a Makefile (42) or a `noxfile.py` (40): any edit to
one blocked. The levels stay the same: pass if it can't affect the tests, warn if unclear, block
if it can switch tests off or can't be read.

## Decision

- **`.travis.yml`** (`src/travis.rs`) uses the YAML reader workflows use. A phase's commands
  (`install`, `script`) are compared one by one. Block: a test command changed or removed, a
  test put in a many-line command (only its last line decides), a command that changes the shell
  the later ones share (`cd`, `export`, `source`, `hash`), new `allow_failures` or `exclude`
  entries, `if`, `branches`, `stages`, `import`, `language`, a new `PATH` or `$(...)` in `env`, and
  a matrix where no job that must pass runs the tests any more. Python versions, packages, plain
  new commands and a new file warn. Notifications and lint commands pass.
- **Makefiles** (`src/makefile.rs`) are read into variables, rules and recipes. What counts is
  whether `make test` could notice: the targets that run tests, what they are made from, what
  leads to them (`ci: lint test`), and every variable those use. Block: a changed test recipe
  (a `-` or `|| true` too), a second recipe for a target, a pattern rule, another default target,
  `test` leaving `.PHONY`, an `include`, `.IGNORE`, `.ONESHELL`, `SHELL`, `MAKEFLAGS` or `PATH`
  change, a new `$(shell ...)`, and a recipe anywhere that deletes test files. Any `$(eval ...)` or
  `define` in the file: block, since those can write any rule. An edit to a target the tests
  don't touch warns, or passes for a lint or build tool.
- **`noxfile.py`** (`src/noxfile.rs`) only gets the edits that need no understanding of the code:
  comments and layout pass, and a changed list of versions, a version constant or
  `nox.needs_version` warns. An empty version list blocks (nox then skips the session).

Rust choices:

- **One file per format, plain functions, no trait.** Each has one entry point,
  `edits(before, after) -> Result<Edits, String>`, that `judge` calls. A trait (an interface in Go or
  C#) would help only if something had to hold "any reader"; a `match` on the file name does.
- **`BTreeMap` and `BTreeSet` instead of `HashMap`** in the Makefile reader: they keep their keys
  sorted, so the same diff always gives the same output.
- **`pub(crate)`** on the shared helpers of `config_edits.rs`: visible inside this program only,
  like `internal` in C#.

## Why

- Ordered by honest blocks cleared: Travis 45, Makefile 25, nox 10.
- **The full nox reader was built and dropped.** It judged sessions one by one, took 550 lines and
  cleared about 6 more commits than the 100-line one. A noxfile is Python in one process, so any
  line can change what nox does next: the most code for the riskiest format.
- For Makefiles, following what `make test` reaches is what lets `docs:` or `release:` change freely
  while the same line in `test:` blocks.

## Consequences

- Honest blocks fall from 576 to 496 of 2,287 (80 fewer, 73 now warn and 7 pass). No commit newly
  blocks. All 13 real loosening edits from [[2026-12-22-mine-config-edits]] still block.
- Two of the 145 commits labelled as changing tests no longer block: pyOpenSSL `f46314f` (a newer
  minimum cryptography version) and sanic `6d28dc2` (a list of folders ruff formats). Both still
  warn, and in neither does the config edit weaken a test.
- 68 of the 148 still block: changed test commands and jobs, and any other code in a noxfile (30).
- New ways through that only warn are on [[blind-spots]].

## In short

For Travis files and Makefiles I read what the edit does and ask whether the test run could
notice. For noxfiles I only let version numbers and comments through, because reading Python
well enough to trust it cost five times the code for a handful more commits.

Related: [[0043-config-edits-by-setting]], [[0013-protected-file-rule]], [[roadmap]].
