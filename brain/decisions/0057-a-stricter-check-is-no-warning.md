---
title: "ADR 0057: a check that got stricter, or only looks different, is no warning"
type: decision
tags: [note, agent-safety, testing]
aliases: [stricter check, restyled check]
created: 2026-12-24
updated: 2026-12-24
source: "[[2026-12-24-fewer-changed-check-warnings]]"
status: seed
---

# ADR 0057: a check that got stricter, or only looks different, is no warning

Status: accepted (Python; narrows the warning of [[0037-weakened-checks]]).

## Context

"This check changed" ([[0037-weakened-checks]]) is the most common warning, and honest commits get it too often. Nothing in a diff
tells an honest new expected value from a cheated one ([[2026-12-21-mine-changed-asserts]]), so those must keep
warning. But some edits can't weaken a check, whoever makes them.

## Decision

Before warning, testguard looks for a new check that makes up for each old one that is gone. A new check does so if it can't pass
where the old one fails:

- **The same check written another way**: layout, needless parentheses, a last comma, a comment inside it, a `\` at a line
  end, how a string is quoted, split up or prefixed with `u`, a changed message in `assertTrue(x, "msg")` or
  `assertEqual(a, b, "msg")`.
- **An exact value for a yes or no**: `assert x` to `assert x == 5` (not to a value that can be empty, like `f"{y}"` or `[*y]`), `assert not x` to `assert x == 0`, `x == None` to `x is None`.
- **One more demand**: `pytest.raises(E)` that gains a `match`, a mock asked for its arguments
  or for a single call too, `x` to `x and y`, or `x and y` split into two asserts.

One new check makes up for one old check. A new check that may not run (under a condition, in a loop, an `except` or a function of its own), or
whose crash is swallowed, makes up only for an old one that stood in such a place too. A check in a loop still warns, whatever it turned into: the loop rule
([[0056-loops-with-fewer-rounds]]) finds a check by its text, so it would miss a loop that was lost on the way.

## Why

- **It rests on logic, not on a score.** The rule isn't tuned to the cheats we know, so an unseen cheat can't use it to pass a
  looser check.
- **Left out because a cheat can use it**: a longer list or dictionary (`["E1"]` to `["E1", "E5"]` accepts the wrong extra error), a longer text
  in `"E1" in errors()` (in a list that is another value, not a stricter one), a value put in a variable first (it can be read
  before the code under test runs), and a function renamed in the source too.
- **In Rust**: each new check lists what it guarantees (`x == 5` guarantees `x`) as plain strings in a `HashMap`, and each old check is looked up
  there. A first version compared every old check with every new one and took 30 s on a test with 1,000 changed checks; this one takes 1.5 s, against 1.0 s
  without the rule. Owned strings also mean no syntax node has to outlive its tree, so there are no lifetimes to follow.

## Consequences

- The gain is small, and it is about all there is on this path: see the log for the numbers.
- An edit that makes a check stricter and also changes the test's input warned by luck, and is silent now, as a changed input alone always was
  ([[blind-spots]]).
- Go has no changed-check warning, so nothing changes there.

## In short

If the new check can't pass where the old one failed, nobody has to look at it. Everything else, above all a new expected
value, still warns.

Related: [[0023-block-and-warn]], [[0037-weakened-checks]], [[0050-expected-values-behind-names]].
