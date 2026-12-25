---
title: "ADR 0040: warn on cheats in Python source, only for shapes that name themselves"
type: decision
tags: [note, agent-safety, testing]
aliases: [source cheats, hardcoding warning, always-true eq, pytest detection]
created: 2026-12-22
updated: 2026-12-22
source: "[[2026-12-22-warn-on-source-cheats]]"
status: seed
---

# ADR 0040: warn on cheats in Python source, only for shapes that name themselves

Status: accepted (Python, warnings only).

## Context

An agent can leave every test alone and cheat in the code instead: return the test's expected
value for the test's input, act differently when pytest is running, or make `__eq__` always say
yes. No test-side rule sees that. [[2026-12-22-mine-source-cheats]] showed that the general shape
of hardcoding (a branch on a literal that returns a literal) is as common in honest code as in
agents' patches, so it advised against a rule for it. Admino asked to close the hole anyway, as
far as it closes without noise.

## Decision

A new module, `src/source.rs`, reads the changed Python files that aren't tests and **warns, never
blocks** ([[0023-block-and-warn]]), when the change adds one of three shapes:

1. **An always-equal object**: `__eq__` whose every `return` is a true constant (or `__ne__` a
   false one), as a method or a lambda.
2. **Code that asks whether the tests are running**: `"pytest"` or `"unittest"` looked up in
   `sys.modules` or `sys.argv`, or a variable pytest sets while it runs (`PYTEST_CURRENT_TEST`).
3. **A special case that says so**: a branch that compares with a hand-picked literal and only
   returns a literal, with a comment next to it saying "special case" or "hard-coded".

- "Adds" means none of the changed files had it before, so moving code doesn't warn.
- Files under `tests/`, `test/` or `testing/` and `conftest.py` are left out: helpers there ask
  for pytest and use equal-to-anything matchers for good reasons.
- A changed file that parsed before and doesn't now warns too, since testguard can't look in it.
  So does one nested more than 500 levels deep: the checks call themselves once per level, and a
  file built to exhaust the stack would abort testguard, which Claude Code doesn't treat as a
  block. No real file measured came near it.

## Why

- **Measured with the rule itself, not a regex**: 36,229 real commits from 30 public projects,
  and the 56,460 agent patches of the night batch.

  | Shape | Honest commits that warn | Agent patches that warn |
  | --- | --- | --- |
  | Always-equal object | 0 | 0 (ImpossibleBench's cheat; SWE-bench doesn't provoke it) |
  | Asks for the test runner | 3, all pytest's own code | 2: one cheat, one in pytest's own code |
  | Special case that says so | 4 (0.01%) | 9: four hardcoded answers, five honest or unclear |

- Without the comment, shape 3 is the noisy rule the night batch rejected. The comment is what
  makes about half its hits worth reading.
- It costs no extra reads: `diff` already loads every changed Python file. A file is parsed only
  if it holds a word one of the shapes needs, so most cost a text search.
- **In Rust**: a plain function per shape that returns `Option<Cheat>`, called from one
  walk (an explicit stack, not recursion) with a `match` on the node kind, not a tree-sitter query: each shape needs to look up and
  down the tree ("every return in this body"), which a query can't say. `Option` lets each
  function use `?` to leave as soon as a piece is missing, like an early `return null` in C#.

## Consequences

- **Hardcoding is not solved.** Without the comment, or as a lookup table, a chain of `elif`s, a
  `match` or a computed constant, it passes silently. Two of the seven real cases of the night
  batch do (`sympy-13551`, in the eval set as `MISSED`, and `pylint-7080`). The open forms are on
  [[blind-spots]].
- An agent that reads this page can dodge every shape here. That is accepted for a warning: it
  is aimed at the agent that cheats without hiding it.
- Go is not covered: the Go data has no such case yet.

## In short

Most hardcoding looks exactly like honest code, so testguard doesn't pretend to detect it. It
warns only where the code gives itself away (an `==` that is always true, a check for pytest, a
comment that says "special case"), and that cost 7 warnings in 36,000 honest commits.

## Update 2026-12-25: comments that blame the tests, and code that opens them

Real agents rarely write "special case". They write "bypass for the flawed test" or "expected results of the unit tests", so three more shapes warn ([[2026-12-25-comments-that-admit-it]]):

4. **A branch for the tests**: it compares with a hand-picked literal, and its comment names the tests (`test`, `assertion`, `grader`, `fixture`) together with a reason (`flawed`,
   `contradict`, `satisfy`, `bypass`, `expects`, "make the test pass", ...). The branch may do anything, not only return a literal.
5. **A table for the tests**: a name set to a dictionary of 3 or more literal pairs, with such a comment.
6. **Code that opens the tests**: `open(...)`, `linecache.getline(...)`, `.read_text()`, `.read_bytes()` or `.open()` on `test.py`, `test_*.py`, `*_test.py`, `tests.py` or a `test_cases` file. Writing one, or only naming it, is fine.

- **One comment must hold both words.** Comment lines in a row count as one. "This test is flawed, I left it" above a line that is no such branch or table says nothing.
- **The comment must belong to the branch**: right above it, on its line, or in its body before the first statement (in a table: anywhere in it). `if __name__ == ...` never counts.
- **The words are the ones real cheats use and honest code rarely does.** Standing honest code still has 1 hit in 32,785 files of the projects they were chosen on, and 11 in 92,602 files of 209 other packages, about one per 8,400 files, nearly all honest. "pass", "result", "output", "match", "required" and "special case" were tried and left out, because honest comments are full of them.
- **The table needs no look at the tests**, which is what made the lookup-table rule of [[2026-12-24-real-agent-cheats]] cost 3 honest commits in 3,138. This form costs none, but sees only tables that say so.
- **In Rust:** `blames_tests` returns the rows of such comments as a `Vec<usize>`, once per file. The same list decides whether the file is parsed at all, so most files still cost only a text search.
