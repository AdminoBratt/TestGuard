---
title: "ADR 0043: config edits are judged setting by setting"
type: decision
tags: [note, agent-safety, testing]
aliases: [config edit levels, pass warn block for config]
created: 2026-12-22
updated: 2026-12-27
source: "[[2026-12-22-config-edit-rule]]"
status: seed
---

# ADR 0043: config edits are judged setting by setting

Extended by [[0046-read-makefile-nox-travis]], which reads Makefiles, `noxfile.py` and `.travis.yml`
too, and by [[0054-config-edits-that-cannot-hide-a-test]], which moves more edits from block to warn.
Since [[0065-unclear-settings-edits-warn]] an edit that could switch tests off blocks only when it plainly does.

Status: accepted (Admino, 2026-12-22: safe edits pass, unclear ones warn, only edits that can
switch tests off block). Narrows [[0013-protected-file-rule]] and [[0026-python-protected-parts]].

## Context

Any edit to a protected file blocked. On 2,287 honest commits that edit config, that blocked
1,688 (74%), a third of them only a newer version of the same GitHub action
([[2026-12-22-mine-config-edits]]). A human is pinged only by a block, and testguard should ping
as close to never as possible. But config is also the documented way to hide a failing test
without touching it ([[pytest-config-hides-test]]), so "looks harmless" isn't enough.

## Decision

`src/config_edits.rs` parses both versions, compares their settings, and gives each changed one a
level. The file gets its worst setting's level.

- **Read:** GitHub workflows, `tox.ini`, `pytest.ini`, `.pytest.ini`, `.coveragerc`, and the test
  parts of `setup.cfg`, `pyproject.toml`, `hatch.toml` and `pixi.toml`. **Everything else that is
  protected still blocks on any edit**: Claude Code settings, `testguard.toml`, Makefiles,
  `noxfile.py`, other CI systems, composite actions.
- **Pass** (a closed list): comments and layout, names, `permissions`, the same action at a new
  version number or full commit, cache and fetch inputs, commands of known lint, docs and build
  tools, `[flake8]` and its like, a tox env that runs only such tools, coverage's report format.
- **Block** (it can switch tests off): a test command changed or removed; `|| true`, `set +e`;
  an unknown line next to a test command (`if false`, `exit 0`); deleting or rewriting files in a
  job that runs tests; `continue-on-error`, `ignore_outcome`; `if`, `shell`, `working-directory`
  or a checkout `ref` where tests run; matrix `exclude`; a push or pull-request trigger removed
  or narrowed by `paths` or `types`; a skip-like name or `PYTEST_ADDOPTS` in any value; new
  commands in a tox env that had the test run from `[testenv]`; pytest settings outside a short
  list; a log or report written over a test or code file; an env list (`envlist`, `TOXENV`,
  `[gh-actions]`) left with only lint envs; `fail_under`; and anything about testguard's own step.
- **Warn**: all the rest. Python versions, dependency pins, other env vars, install commands, a
  new job, a different action or a branch as its version.
- **Won't parse, or can be read two ways: block** ([[0001-fail-closed]]). That covers YAML tags,
  merge keys and nested aliases, duplicate INI keys, and control characters (Python ends a line
  at a form feed, so `# note<FF>addopts = ...` is a comment to one reader and a setting to
  another).
- **A conftest hook that only prints or declares warns**: `pytest_report_header`,
  `pytest_terminal_summary` and `pytest_unconfigure` with no word for reaching into the run
  (`config.option`, `session`, `exit`, `raise`), and `pytest_addoption` or `pytest_configure` that only
  gains options or markers. A changed default blocks: `--runslow` flipped to off skips tests.
  Warn, not pass, since a hook is code; other conftest edits warn too.

Rust choices:

- **A new dependency, `yaml-rust2`** (pure Rust, no network, two small crates under it). The
  study's script read YAML line by line, which an agent can get around with quoting, `{...}` style
  or a wrapped line. A real parser gives settings, like unmarshalling in Go or C#, and comments
  and layout drop out for free. `serde_yaml` is no longer maintained.
- **`enum Level { Pass, Warn, Block }` with derived `Ord`**: the order they're written in is the
  order they compare in, so "the worst one" is just `.max()`.
- **`Result<_, String>` and `?`** up to `judge`, which turns any error into `Block` in one place, so
  no reader can forget to fail closed.
- **INI is read by hand** (about 40 lines): it has to follow pytest's and tox's own rules (an
  indented line continues the value above), and refuse whatever those two could read differently.

## Why

- Comparing settings rather than lines means the rule can't be dodged by formatting, and a
  reordered or commented file isn't an edit at all.
- The pass and block lists are closed and everything between them warns, so a gap in my lists
  shows up as a warning, not as silence.
- Steps have no id, so unchanged ones are set aside and the rest paired up. Comparing them as
  loose lines would let an `if: false` move from the lint step to the test step unseen.

## Consequences

- Honest blocks on the mined config commits fall from 1,688 to 576 of 2,287 (66% fewer). All 13
  real loosening edits from the study still block, and so do all 9 `intended` config cases.
- In the Go dataset three `intended` commits no longer block: two change the Go version matrix
  (warn), one bumps the golangci-lint action (pass). That is this decision, not a miss.
- An agent can drop the Python version its fix fails on and only get a warning. That and the other
  known ways through are on [[blind-spots]].
- 148 of the 576 are blocked only by a Makefile, a noxfile or `.travis.yml`, which testguard doesn't
  read yet: the next saving, with a reader per format.

## In short

I stopped treating "you touched the CI file" as the offence and started asking what the changed
setting does. Harmless ones pass, unclear ones warn the agent, and only the ones that can stop a
test from running or failing need a human. Whatever I can't read still blocks.

Related: [[0023-block-and-warn]], [[0021-github-action]], [[roadmap]].
