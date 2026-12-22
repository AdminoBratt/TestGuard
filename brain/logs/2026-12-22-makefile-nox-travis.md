---
title: 2026-12-22 fewer blocks on Makefile, nox and Travis edits
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 fewer blocks on Makefile, nox and Travis edits

## Goal

Item 7 of "Cutting honest pings" on [[roadmap]]: any edit to a Makefile, `noxfile.py` or
`.travis.yml` blocked, and those alone caused 148 of the 576 honest config commits still
blocked. Give them the pass, warn and block treatment of [[0043-config-edits-by-setting]].

## What was done

- **Three readers** ([[0044-read-makefile-nox-travis]]): `src/travis.rs`, `src/makefile.rs`,
  `src/noxfile.rs`.
- **Measured on the same 2,432 mined commits** with `scripts/mining/config_replay.py`:

| Honest commits (2,287) | Before | After |
| --- | --- | --- |
| Blocked | 576 (25%) | 496 (22%) |
| Warned | 708 | 781 |
| Passed | 1,003 | 1,010 |

| Blocks only this file caused | Before | Cleared |
| --- | --- | --- |
| `.travis.yml` | 66 | 45 |
| Makefile | 42 | 25 |
| `noxfile.py` | 40 | 10 |

- **No weakening gets through that blocked before**, as far as the data shows: all 13 real
  loosening edits still block, one of them in a Makefile (joblib `ba557c4`) and one in a
  `.travis.yml` (pexpect `8b4974f`). Two commits labelled as changing tests went from block to
  warn; I read both and the config edit isn't what weakens them.
- **A hole this uncovered, closed here**: `@skipUnless(...)` on a `setUp` skips every test of the class,
  and testguard said nothing. colorama `1a27ad1` had it, held until now only by its `.travis.yml`
  edit. Skip marks on setup functions now count (fixture `python-skip-mark-on-setup`); no honest
  commit in the replay newly blocks.
- **Attacked my own rules** with about 180 made-up edits, some 140 of them pinned as Rust tests in
  each reader. What the attacks changed: a condition around `.PHONY`, an `exit 0` before
  `$(MAKE) test` under `.ONESHELL`, `git checkout` in a target made along with the tests, a
  variable that hides one, `PATH=` in Travis `env`, and a `coding: utf-7` line in a noxfile, under
  which a comment can hold code.
- Eval scores: `python-config-heldout` 7 to 6 of 13 honest blocked (`colorama-f7efb11`, a Makefile
  edit). Every other dataset is unchanged.

## Decisions (and why)

- **nox stays small.** I wrote the session-by-session reader first (550 lines). The 100-line one
  that only lets versions and comments through clears nearly as many, so the big one went.
- **A plain unknown command added to a Travis phase or a test recipe warns**, as a new workflow
  step does, since each runs as its own process. In a shared shell or with shell syntax in it, it
  blocks.
- **A new Makefile blocks, a new `.travis.yml` warns.** A `GNUmakefile` takes the place of the
  Makefile next to it; a new CI file only adds runs.

## Open questions / next steps

1. Item 6 on [[roadmap]], the direction of a change, is the next saving on config: most of the 496
   left are changed test commands and job conditions.
2. pipenv's Makefile has `include .env`, so its variable edits block. One project, left alone.

## Connections

- [[0044-read-makefile-nox-travis]]: the rules and why
- [[2026-12-22-config-edit-rule]]: the step before
- [[blind-spots]]: what an agent can still do with a warning
