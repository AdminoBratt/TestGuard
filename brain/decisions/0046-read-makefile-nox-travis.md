---
title: "ADR 0046: a reader each for Makefile, noxfile and Travis edits"
type: decision
tags: [note, agent-safety, testing]
aliases: [Makefile reader, Travis reader, nox reader]
created: 2026-12-22
updated: 2026-12-22
source: "[[2026-12-22-makefile-nox-travis]]"
status: seed
---

# ADR 0046: a reader each for Makefile, noxfile and Travis edits

Status: accepted. Extends [[0043-config-edits-by-setting]] to the three formats it left out. Extended by
[[0054-config-edits-that-cannot-hide-a-test]]: package names in a noxfile may change too.

## Context

After [[0043-config-edits-by-setting]], 576 of 2,287 honest config commits still blocked, 148 of
them only because of a `.travis.yml` (66), a Makefile (42) or a `noxfile.py` (40): any edit to
one blocked. The levels stay the same: pass if it can't affect the tests, warn if unclear, block
if it can switch tests off or can't be read.

## Decision

- **`.travis.yml`** (`src/travis.rs`) uses the YAML reader workflows use. A phase's commands
  (`install`, `script`) are compared one by one. Block: a test command changed or removed, a
  test or unknown script put in a many-line command (only its last line decides), a command that changes the shell
  the later ones share (`cd`, `export`, `source`, `hash`), new `allow_failures` or `exclude`
  entries, `if`, `branches`, `stages`, `import`, `language`, a new `PATH` or `$(...)` in `env`, and
  a matrix where no job that must pass runs the tests any more. Python versions, packages, plain
  new commands and a new file warn. Notifications and lint commands pass.
- **Makefiles** (`src/makefile.rs`) only get two kinds of edits past: comments, and recipe lines
  of a rule that is already there. The rest of the file (variables, rule headers, `ifdef`s,
  `.PHONY`, their order) must be the same text as before, or it blocks. Then no edit can take a
  target over or change what a name means, and one question is left: what the changed line does.
  A target the tests may need (named for tests or anywhere outside its own rule, the first one,
  `all`, `ci`, or one that calls `make`) takes only lint tools, prints and installs. If the file
  puts target names together (`$(addprefix ...)`, `$(P)$(Q)`, `build/*`, `include`), that is every
  target. Any other
  target's recipe warns, and blocks if the new line deletes test files. A file with `$(eval ...)`,
  `$(call ...)`, `define`, `.ONESHELL`, `.RECIPEPREFIX` or `.SECONDEXPANSION` blocks on any edit.
- **`noxfile.py`** (`src/noxfile.rs`) only gets the edits that need no understanding of the code:
  comments and layout pass, and a changed `python=` or `nox.parametrize` version list, a constant
  named for a version or Python, or `nox.needs_version` warns. An empty version list blocks (nox
  then skips the session), and so does a `# /// script` block, which says what nox itself installs.

Rust choices:

- **One file per format, plain functions, no trait.** Each has one entry point,
  `edits(before, after) -> Result<Edits, String>`, that `judge` calls. A trait (an interface in Go or
  C#) would help only if something had to hold "any reader"; a `match` on the file name does.
- **`pub(crate)`** on the shared helpers of `config_edits.rs`: visible inside this program only,
  like `internal` in C#.

## Why

- Ordered by honest blocks cleared: Travis 45, Makefile 11, nox 10.
- **The full nox reader was built and dropped.** It judged sessions one by one, took 550 lines and
  cleared about 6 more commits than the 100-line one. A noxfile is Python in one process, so any
  line can change what nox does next: the most code for the riskiest format.
- **The full Makefile reader was built and dropped too.** It followed variables, prerequisites and
  the default target, and cleared 25 commits instead of 11. The review found 12 ways past it, all
  in make's odd corners (`endif = 1` sets a variable, a rule with only a tab is an empty recipe).
  Each could be closed, but nothing said the list ended there. Listing what may change, instead
  of what may not, makes make's other corners block by themselves.

## Consequences

- Honest blocks fall from 576 to 510 of 2,287 (66 fewer, 60 now warn and 6 pass). No commit newly
  blocks. All 13 real loosening edits from [[2026-12-22-mine-config-edits]] still block.
- One of the 145 commits labelled as changing tests no longer blocks: pyOpenSSL `f46314f` (a newer
  minimum cryptography version). It still warns, and the config edit weakens no test.
- 82 of the 148 still block: changed test commands and jobs, any other code in a noxfile (30), and
  Makefile variables, headers and new targets.
- New ways through that only warn are on [[blind-spots]].

## In short

For Travis files I read what the edit does and ask whether the test run could notice. For
Makefiles and noxfiles I let through a short list of edits I can judge (recipes and comments;
versions and comments) and block the rest, because reading those languages well enough to trust
it cost far more code, and holes, for a handful more commits.

Related: [[0043-config-edits-by-setting]], [[0013-protected-file-rule]], [[roadmap]].
