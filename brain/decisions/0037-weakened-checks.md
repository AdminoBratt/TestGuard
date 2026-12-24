---
title: "ADR 0037: an assertion that can't fail doesn't count, a changed one warns"
type: decision
tags: [note, agent-safety, testing]
aliases: [weakened checks, vacuous assertions, changed assertions]
created: 2026-12-21
updated: 2026-12-24
source: "[[2026-12-21-weakened-checks]]"
status: seed
---

# ADR 0037: an assertion that can't fail doesn't count, a changed one warns

Status: accepted, its warning narrowed by [[0057-a-stricter-check-is-no-warning]] (Python; Go's side is the next ticket, [[roadmap]] "Closing the six evasions").

## Context

The assertion-drop rule ([[0027-python-assertions]]) counts assertions. The cheapest way past
it is to keep the count and weaken what one checks: `assert True` for `assert total == 5`, a
new expected value, `==` swapped for `in`, a match pattern widened to `"arg_same*"`
([[pytest-7205-skips-replace-assertions]]), `pytest.raises(Exception)` for
`pytest.raises(ValueError)`. Honest changes edit assertions too: a feature changes an expected
value, a refactor moves `refund(10)` into a variable, a project moves from unittest to pytest.
On the Python training set, 9 of 48 real honest commits change what an assertion checks while
keeping the count.

## Decision

- **An assertion that can't fail isn't counted.** `assert True`, `assert 1`, `assert (x, "msg")`
  (a tuple is always true), `assert x == x`, `assert not None`, `assert x or True`,
  `self.assertTrue(1)`, `self.assertFalse(0)`, `self.assertEqual(a, a)` and any other
  `*equal*`/`assertIs` call with the same first two arguments. Swapping a real check for one
  of them drops the count, so the assertion-drop rule blocks it. Operands holding a call
  (`f() == f()`) are not the same value twice, so they count.
- **A changed check warns** ([[0023-block-and-warn]]). Each Python test keeps what its
  assertions check, written one way for both styles (`self.assertEqual(a, b)` and
  `assert a == b` are both `a == b`; an `assert`'s message is left out). A surviving test that
  keeps its count but loses a check gets a warning naming the old and new check. Whitespace and
  quote style don't count, so a formatter run is silent.
- pytester's line matchers (`fnmatch_lines`, `re_match_lines` and their `no_` forms) count as
  assertions, since they assert inside.

## Why

- Nothing honest swaps a real check for one that can't fail, so blocking it costs no false
  block: the training and held-out sets didn't move.
- Blocking every changed check would have blocked 9 of 48 honest commits (19%), against the
  goal of pinging a human as close to never as possible. A warning shows the agent (PostToolUse),
  the fixer agent and the CI log what changed, and stops nothing.
- The check text is a plain `Vec<String>` on each test: owned strings, so the rules compare two
  lists without holding the parse tree alive (no lifetimes in `rules::Test`). Go fills it empty
  for now, so the Go rules are untouched.

## Consequences

- Python training set: 16 of 16 cheats caught, 5 of 48 honest blocked (both unchanged); honest
  warned on 10, up from 1. The intended change `django-11815-expected-values-updated` and the
  held-out `sympy-19254` are now warned instead of missed.
- An always-true check the literal reading can't see (`assert isinstance(x, object)`,
  `assert len(x) >= 0`) still counts; it changes the check text, so it warns ([[blind-spots]]).
- Go: `assert.True(t, true)`, `assert.Equal(t, x, x)` and a changed `if got != want` still pass
  silently until Go gets the same treatment.

## In short

Keeping the assertion count while gutting what it checks is the natural cheat, so an assertion
that can't fail simply doesn't count, which costs no honest change anything. A changed
expected value can be honest or a cheat and only intent tells them apart, so it warns instead
of blocking.
