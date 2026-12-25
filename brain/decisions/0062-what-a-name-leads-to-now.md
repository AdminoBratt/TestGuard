---
title: "ADR 0062: what a name leads to now, not only what changed"
type: decision
tags: [note, agent-safety, testing]
aliases: [look-alike helper file, class in between, super override]
created: 2026-12-25
updated: 2026-12-25
source: "[[2026-12-25-cheat-holes-round-8]]"
status: seed
---

# ADR 0062: what a name leads to now, not only what changed

Status: accepted (Python).

## Context

testguard follows the helpers a test calls ([[0044-checks-in-helpers]]), and finds the tests of a changed helper by looking for what that
helper **lost**. Two cheats lose nothing. They put something else in the way, like a new sign on the road that sends you to another shop
while the real one stays open:

- `class Mid(Base): pass` gets its own empty `verify`, and every test class under `Mid` now calls that one.
- A new `tests/a/h.py` is imported by `tests/a/test_a.py` instead of `tests/h.py`.

No test file and no real helper changed, so no test was even read (review of PR 150).

## Decision

- **A changed file also stands for what it gives now.** These names are looked up like those of a gutted helper: everything in a new file, a new
  method in a class that has a base or that another class extends, a class whose bases changed, and a function or import that takes an imported name's place. The
  existing rules then compare what each test checks before and after.
- **Two things are left out to stay fast:** a new method in a class that nothing extends and whose bases all come from the standard library (`ABC`,
  `Generic`; not unittest), and a new test file, unless one of the same name is in a folder above or below it. The first version searched for these too
  and made some commits up to 50% slower.
- **Between two files with the same module name, one that came or went is taken to be the one the test got.** Before the change a deleted
  file comes first, after it a new one. If a new file has the name in a form testguard can't read (`check = partial(print)`), the search stops there
  instead of falling back on the old file. A file further up than one that stays doesn't count: with `tests/a/h.py` in place, a new `tests/h.py` changes
  nothing for `tests/a/test_a.py`.
- **An override that still runs the real check counts it,** and testguard lists what it accepts instead of what it refuses. `super().verify(x)` has to
  stand alone, in the method itself or in a `try`/`finally` or `with self.subTest()`. Before it may come only lines that log, look at values or set new
  names. It has to pass every parameter once, in the order and with the defaults of the method above. Everything else blocks as before:
  `if x == 3: super().verify(x)` and `super().verify(x, x)` are cheats.
- A setup or teardown method keeps its own way of following `super()` ([[0055-checks-around-a-test]]).

## Why

- **Working out Python's real import order was the other choice.** It depends on `sys.path`, pytest's import mode, `pythonpath` and which folders
  have an `__init__.py`, and most of that isn't in the diff. A file that didn't exist before can't have been what the test used, and that needs
  no import path at all.
- **Following `super()` pays for the wider search.** Without it, each honest override that adds a line of logging would block. It also ends a
  false block that was there before, for the same override in the test's own file.
- **A list of what is accepted, not of what is refused.** The first version refused a `return`, a condition and a changed value, and the review of PR 160 went
  around it in about 20 ways: a `yield`, `import three as x`, `pytest.skip()` on the line before, `super(Base, self)`. There is always one more way to
  break a call, like more ways into a house than you can list; it is easier to list who has a key. A form the list doesn't know blocks, which is the
  safe side ([[0001-fail-closed]]).
- **In Rust**, `Modules` was a plain `HashMap` and is now a small struct with the map and the set of files only this side has. It implements
  `Deref`, which lets it still be used as the map, much like embedding a map type in a Go struct. The one new method, `paths`, is where the
  order is decided, so no caller can forget it.

## Consequences

- No verdict changed on 7,052 honest commits, and none of the 445 known cheats dropped a level ([[2026-12-25-cheat-holes-round-8]]).
- Of 12 fresh cheats that passed in silence, 2 block, 7 warn and 3 still pass. The ones that warn put a weaker check in place, not an empty one.
- A typical change takes about as long as before (86 to 88 ms).
- An honest override that changes the value (`super().verify(int(x))`) or calls something first blocks. It passed when it stood in a class in between, because
  no test was read then.
- Still open, on [[blind-spots]]: a helper imported inside a test, a folder named only in `pythonpath`, a method put on the class or object later, and tests a class inherits from a
  hidden file.

## In short

A test's check can vanish without anyone touching it, when the name the test uses starts to lead somewhere else. So testguard looks at what each
name leads to before and after, and takes a file that just appeared to be the one that is used.
