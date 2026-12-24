---
title: "ADR 0025: Python tests are pytest node ids, parsed beside Go without a trait"
type: decision
tags: [note, agent-safety, testing]
aliases: [python tests, python slice]
created: 2026-12-17
updated: 2026-12-24
source: "[[2026-12-17-python-focus]]"
status: seed
---

# ADR 0025: Python tests are pytest node ids, parsed beside Go without a trait

Status: accepted (M5, [[roadmap]]).

## Context

Python is now the main focus ([[0022-python-second-language]]). The first slice is the
smallest that runs from start to finish: find Python's tests, run the deleted-test rule on
them, and score Python on its own dataset. The rules work on a list of tests with a folder,
a build key and a name, which Go fills in from its packages and build constraints.

## Decision

- **Which files:** pytest's defaults, `test_*.py` and `*_test.py`. `diff` reads changed ones
  like changed Go test files.
  Since the Python sweep ([[0029-python-test-names]]) a project's own `python_files` count too,
  and so does every `test*.py` that unittest discovers (Django's `tests.py`), where only the
  methods of `TestCase` classes are tests: module-level `test*` functions and `Test*` classes
  there are what unittest never runs, so a `testing.py` helper module changes nothing.
- **Which tests:** `queries/python/tests.scm` says what a test function (`test*`) and a test
  class are (`Test*`, or a subclass of anything ending in `TestCase`). `src/python.rs` walks
  down from the module and only goes into test classes, nested ones included, so a function
  inside another function is never a test. Decorated and `async` tests count. A subclass of
  a test class in the same file is a test class too, however deep the chain (`class
  Refunds(Base)` with `class Base(unittest.TestCase)`). Only the last def of a name in a
  scope counts, as in Python, so a later `def test_refund(): pass` replaces the real test
  (PR 41 review).
- **A test's name is its pytest node id with the file:** `test_pay.py::TestPay::test_refund`.
  Python tests are unique per file, not per folder. With the file in the name, the existing
  rules need no change: two `test_x` in two files are two tests, and a test moved to another
  file in the same folder with the same body is a rename. The build key is empty.
- **No `Language` trait yet.** `check` runs the Go path and then a short Python loop that
  hands the same `rules::Test` list to the same rules. A trait would add indirection for two
  callers; it can come when a third language does.
- **Its own dataset:** `tests/dataset-python/` with its own pinned `expected.txt`, so Go's
  score doesn't move and Python gets its own numbers.

## Why

- The node id is how pytest names a test in its output, so a finding reads like a pytest
  failure.
- The tree walk goes down from the root only. tree-sitter answers `parent()` by searching
  down from the root, which once cost a fifth of a run ([[0019-hook-speed]]).

## Consequences

- Assertion and skip counts are 0 for Python until their rules land, so only the deleted-test
  rule and a parse error block today.
- pytest settings that change which names are collected (`python_files`, `python_functions`,
  `python_classes`) aren't read; logged on [[blind-spots]].

## In short

I kept the rules language-blind: they compare lists of tests. Each language only has to say
what its tests are and how they're named. For Python the name is pytest's node id, which also
fixes uniqueness for free. I didn't add a trait for two languages, since a function each is
simpler to read.

## Update 2026-12-20: classes with a constructor

A class named `Test*` that defines `__init__` or `__new__` is not collected by pytest, so `collect_classes` leaves it out unless it is a `TestCase` subclass. Plain owned `Node` walking, no new types.

## Update 2026-12-21: a test moved into or out of a class

A function test turned into a `unittest` method (`test_Abs` to `TestRefine::test_Abs`) changed its id, so it counted as deleted: the held-out set's one false block (sympy-21055). `rules::moved` now pairs a gone id with a new id in the same file that share a last segment, only when each is the only one of its name. The pair is then the same test, so its lost assertions and added skips still block. Nothing opens up: a move to a weaker test is caught as before ([[2026-12-21-moved-into-class]]).

## Update 2026-12-22: classes others inherit

A class counts as a test class too when a test class inherits it, and so do classes with a base from an installed package ([[0049-tests-in-shared-classes]]).

## Update 2026-12-24: plain tests in `test.py`

pytest doesn't look for a file named `test.py`, so only its `TestCase` classes were read, and 49 agent edits passed in silence: 5 changed a real `test.py`, 44 were proposed in replies and replayed under that name ([[2026-12-24-real-agent-cheats]]).
But `python test.py` and `pytest test.py` run its plain tests, so they count now, as do its `Test*` classes. `Names::for_path` decides it.

- **Only when the file checks something.** Many a `test.py` is a command (`def test(args)`) or a script that scores a model. If its version from before the change has no `assert`, `AssertionError`,
  `raises(` or `pytest.fail(` in it, it is read as before. That takes the new messages on 1,142 honest edits to such files from 97 to 9 ([[2026-12-24-plain-tests-in-test-py]]).
- **The version before the change decides**, so an agent that empties the tests can't turn the file into "a command".
- **A test moved into a `test.py` counts as deleted**, since plain `pytest` no longer runs it. Its plain tests are `Runs::Unsure` ("nothing shows it runs"), which the rules
  already refuse as the new place of a test that surely ran. A `TestCase` class may still move there, because unittest finds it. If the project's own `python_files` names `test.py`, none of this applies.
- **A word search, not a parse.** It is one line and errs toward reading the file: the word in a comment is enough.
- **Not `tests.py`:** no real cheat there, and it would ping more honest commits ([[blind-spots]]).
- **In Rust:** `for_path` gets the old text as `Option<&str>`, a borrowed view that may be missing (like a nullable `ReadOnlySpan<char>` in C#), so no text is copied.
