---
title: "ADR 0031: what a Python test file gets from imported names"
type: decision
tags: [note, agent-safety, testing]
aliases: [imported skips, python imports]
created: 2026-12-20
updated: 2026-12-22
source: "[[2026-12-18-python-sweep]]"
status: seed
---

# ADR 0031: what a Python test file gets from imported names

Status: accepted (M5, [[roadmap]]).

## Context

A Python test can be switched off by something defined in another module: a helper that calls
`pytest.skip` (`from helpers import needs_db`), or a project skip mark
(`@requires_cftime`, which xarray defines in `xarray/tests/__init__.py` as
`has_x, requires_x = _importorskip("x")`). [[0028-python-skips]] counted skips only in the
test's own file, so both passed. xarray 01e7d9b was a real case ([[testguard-eval-set]]).

## Decision

- A test file's `from <module> import <name> [as <alias>]` statements (and `import *`) are
  resolved to files: a relative module from the file's folder, an absolute one from the repo
  root, `src/`, or any folder above the test, as `<m>.py` or `<m>/__init__.py`
  (`python_module_paths`). That is a guess, not Python's import rules, so a module that isn't
  found counts as no skips.
- Each such module is read in the same version as the test (before with before, after with
  after) and `python::exported_skips` lists the names that hold a skip: a function that calls
  a skip, and a name bound to a skip mark, directly or through a call to a function of the
  module that holds one (the tuple form too).
- A test counts a skip each time it uses an imported name that holds one, in its decorators, its
  body, its parameters (a fixture), and in class- and module-level marks and setup functions.
- `diff` loads the modules a changed Python test file imports, and, when a changed non-test
  module mentions skip or xfail, the test files that mention its name (`git grep -w`), so a test
  file that didn't change is checked against a changed helper. Python tests that mention a
  helper by name only are found; the match is by file stem.

- The same resolution finds base classes: `class Refunds(BaseTest)` with `BaseTest` imported
  from a module where it is a test class (`Test*`, a `TestCase` subclass, or a subclass of
  one there) is a test class here too, so deleting one of its tests blocks. It used to pass
  (the row on [[blind-spots]]).
- (2026-12-21) The base class is followed through a chain of modules, up to five
  (`BASE_HOPS`): Django's `RadioSelectTest(ChoiceWidgetTest)` gets `TestCase` two files away.
  Past the test file only the imports a class uses as its base are read, never `import *`
  ([[2026-12-21-django-base-classes]]). In Rust it is a plain recursive function with a hop
  count, which also ends an import cycle, instead of a visited set to thread through.
- (2026-12-22) A skip is followed through modules that only pass its name on
  (`from app.a import need` in `app/u.py`), under another name, by `import *`, and any number
  of modules deep ([[2026-12-22-passed-on-skips]]). Each name is followed on its own
  (`given_skips`), so the rest of a module in between isn't read. For tests that didn't change,
  the search starts from the names a changed module gives with more skips than before
  (`gained_skips`) and goes one module further per round. A module that starts taking a name from
  one that already skipped counts too, though it mentions no skip itself.
- A name that the module in between surely replaces later, by its own `def` or `class` or another
  `from` import directly in the module, is not followed to the earlier import. One replaced in an
  `if` or a `try` still is: `try: from gone import need` would otherwise hide the skip.

## Why

- No import resolution engine: a path guess errs by missing a helper (a miss it had before), never
  by blocking something new.
- Reading both sides of the module means an agent can't skip every test by editing one helper,
  and an honest helper edit with no skip in it changes nothing.

- Following a name reads the import lines off the text first (`mentioned_imports`) and parses only
  if some module on the way holds a skip under that name. Parsing every module on the way made
  the slowest small edits up to twice as slow.
- Each answer is remembered per side (`GivenSkips`), and `import *` is worked out once for the
  whole module, not once per name: with 30 modules that star-import each other and 50 changed
  tests, a check took over 4 s, and now takes 0.1 s.
- In Rust the walk is a loop with a list of places still to visit and a set of those seen, not a
  recursive function: a cycle ends, and a chain of thousands of modules can't overflow the stack.
  `get: &mut dyn FnMut(&str)` is a function passed in, like a Go `func(string)`: `diff` passes one
  that loads files as they are asked for, `check` one that only looks them up, so both follow a
  name by the same code.

## Consequences

- One `git grep` per changed non-test module that mentions a skip.
- Honest edits that add a skip-holding name to a helper (`needs_gpu`) used by many tests block each
  of them, as a new skip helper in a test file already does ([[blind-spots]]).
- The eval dataset can't show it for xarray 01e7d9b: the case folder holds only the touched test
  file, not the module with the mark. Since 2026-12-21 `scripts/patch_case.py` also keeps the
  modules a test class takes its base from; skip-holding modules are still left out.

## In short

A skip doesn't have to be in the test file. testguard follows `from x import y` to the module,
asks whether `y` skips, and counts it where the test uses it, reading the module before and
after the change like the test itself.
