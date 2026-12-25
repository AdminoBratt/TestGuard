---
title: "ADR 0061: the same hook in other words, and the tox command left behind"
type: decision
tags: [note, agent-safety, testing]
aliases: [reworded hooks, left behind]
created: 2026-12-25
updated: 2026-12-25
source: "[[2026-12-25-reworded-hooks]]"
status: seed
---

# ADR 0061: the same hook in other words, and the tox command left behind

Status: accepted. Extends [[0060-settings-edits-with-both-sides-read]].

## Context

Two edits were judged the wrong way round. A pytest hook that was only reworded blocked. A tox env that no longer ran a test only warned:
`env_list` went from `py311` to `py312` while the command still said `py311: pytest`, and tox passes with nothing to run.

## Decision

**A hook in other words warns.** Before two versions of a hook, or of a helper that skips, are compared, both are put in one form (`reworded` in `src/python.rs`):

| Two ways to say it | What still blocks |
| --- | --- |
| `if a:` that holds only `if b:`, and `if a and b:` | Any `else` or `elif` that belongs to either, another order, `or` |
| `@pytest.mark.tryfirst` (`trylast`, `hookwrapper`) and `@pytest.hookimpl(tryfirst=True)` | Any other value or mark |
| A hook with and without an argument it never names: pytest passes them by name | A default value, a type hint that calls something, a body with `locals()`, `eval` and the like, any function that isn't a hook |
| A return type in brackets | A bracket that calls: `A(B)` |

**An on/off option that goes with its code warns.** When `parser.addoption("--x", action="store_true")` and `if config.getoption("x"):` go together, the code only ran with `--x`, and `--x` is now an
error. It still blocks when the option stays and only its code goes, when it has a default or another name, when any changed Python file still names it or declares a new option, or when a
changed script or config passed it.

**A tox command left behind blocks.** testguard works out which commands each env runs (its own section or `[testenv]`, the factors before a command, `{[section]key}`), before and after. It blocks when an env that
ran the tests is replaced by one that differs only in its versions and has no test command, or when no env that is left has one. It reads tox.ini, setup.cfg, `[tool.tox]` and the `[gh-actions]`/`[gh]` map.

## Why

- **One form for both sides, not a list of allowed edits.** Each rewording keeps the meaning, so it can be applied to both versions without knowing which edit was made.
- **When in doubt, each part does what it did before.** Code that can't be put in one form blocks. A tox command testguard can't read (`python run_all.py` that is new, a factor range) counts as a test, so an honest
  version bump doesn't get a new block.
- **In Rust**: `reworded` collects its changes as byte ranges with their new text and applies them from the back, so an earlier range stays valid. That is simpler than changing the tree, which tree-sitter
  can't do. `Range<usize>` is a start and an end, like the two indexes of a Go slice expression.

## Consequences

- Honest commits blocked: 148 to 143 of 5,733. No commit got a new block.
- No known cheat dropped a level. One went from warn to block, and so did 6 of 24 fresh ones.
- Left out on purpose: a new `pytest_generate_tests`, a setting on another library, environment variables, `os.environ["DJANGO_SETTINGS_MODULE"]`. Each would clear one commit we have seen, with a rule of its own.
- The same tox cheat made in a workflow (`tox -e py312`) still only warns ([[blind-spots]]).

## In short

If two versions of a hook do the same thing, testguard no longer blocks the change. If a tox env stops running tests because its command stayed under the old name, it does.
