---
title: "ADR 0049: a shared class's tests count once, where they are written"
type: decision
tags: [note, agent-safety, testing]
aliases: [shared test classes, mixins, inherited tests]
created: 2026-12-22
updated: 2026-12-25
source: "[[2026-12-22-shared-test-classes]]"
status: seed
---

# ADR 0049: a shared class's tests count once, where they are written

Status: accepted (Python). Since [[0063-skips-and-lost-tests-in-shared-code]] a class that stops running an inherited test blocks,
even while another class still runs it.

## Context

A Python project often writes tests once in a shared class (a "mixin") and lets several test
classes inherit them, like one exam paper handed to several classes. pytest runs them in each
class that inherits. testguard looked for classes named `Test*` or with a `TestCase` base, so it
never opened the shared one: [[2026-12-22-mine-python-round-3]] found about 1,650 tests in 26 of
90 projects that could be deleted, emptied or skipped with no finding.

## Decision

- **Any class a test class inherits holds tests**, however far up, in the same file or an imported
  one. Its tests are named where they are written: `base.py::PayMixin::test_a`.
- Outside test files this counts only in test code by its path, or a package's own test kit
  (`zarr/testing/store.py`), so `class TestClient(Client)` doesn't turn the source's
  `Client.test_connection` into a test.
- When only the file with the shared class changes, the files that import it are searched for by
  name, through any modules in between, to learn that a test class inherits it.
- If the last test class **in the same file** stops inheriting it, its tests are gone and that
  blocks. For a class used from another file testguard can't be sure it has read every user, so
  it doesn't.
- **A base from an installed package** (`webtest.WebCase`) counts as a test class in test code: the
  package isn't there to read, and in a test file such a class with `test*` methods nearly
  always is one. A base from Python's own library doesn't (`class Fake(Path)`), except a `TestCase`.
- **A `TestCase` made inside a function** (`def make(kind): class _T(TestCase)`) counts, except in a
  test, where it's test data.
- **A test that ran for sure and now only may run blocks** ("nothing shows that test ... still
  runs"). Without this, the rules above would let an agent switch a test off and have it still
  count: give its class a base testguard can't read, wrap it in a function nobody calls, or leave
  only subclasses that never run it. A test that was unsure before and still is gives no finding.
- **Only a plain subclass surely runs what it inherits:** no skip in its decorators, attributes or
  setup, not under an `if`, no odd `__test__`, its name not bound again. It doesn't run a test
  whose name it binds itself, unless its method calls the one it replaces. A list of what is fine,
  because a list of tricks never ends. When a class stops being plain, the other files with a
  user of the same shared class are looked up first.
- **A test whose own class ran it and that now runs only in subclasses is a warning.** It is an
  honest way to share tests, but Python has more ways to switch a subclass off than can be
  followed (`setattr`, a skip under another name). So a person gets to look, and nothing blocks.
- **`__test__ = <expression>`** is one skip, not off. `__test__ = False` in a shared class is a skip
  too, since a subclass can switch it back on.
- In `class T(TestCase, Mixin)` the `assertEqual` is unittest's, as Python has it, not a stub in the
  mixin. Only when `TestCase` really comes from `unittest`: a project's own class of that name is read.

## Why

- **Once, not per subclass:** the other way names every inherited test under every class that runs
  it. That is closer to pytest, but one weakened test would give dozens of findings. What it would
  add is on [[blind-spots]].
- The tests keep pytest-like ids unique per file ([[0025-python-test-identity]]), so the rules compare them as before.
  A test moved from `TestCard` up into a new `PayMixin` in the same file is still paired with itself.
- **Its own answer (surely, inherited, unsure), not an extra skip:** a skip count would print "1 before, 2 now" for a test
  with no skip in it, and removing a real skip could hide the new doubt.
- **In Rust:** `enum Runs` derives `Ord`, so "runs less surely than before" is `new.runs > old.runs`:
  the variants are ordered as they're written, like the numbers behind a C# enum.
- `HashMap<String, HashMap<String, Users>>` holds file, class, and what is known about
  the test classes that use it. It is a `Dictionary` of dictionaries in C# terms; a graph type would be more code for one
  walk. The walk keeps its own `Vec` of what's left to visit, so a long chain can't overflow the
  stack.

## Consequences

- The same probe now finds 19 unseen tests where it found 960 (34 projects), and 4 where it found
  735 (15 more; another 97 sit in files the probe itself broke, which block). The 23 left are
  classes nothing inherits, or web controllers.
- 2 more of 1,563 honest commits block, the new warning fires on none of 1,888 commits, and the
  median check is as fast as before (4% more time over all of them).

## In short

Tests in a shared class now count, once, in the file where they're written. I didn't list them
under every class that runs them, because one bad edit would then ring the alarm dozens of times.
