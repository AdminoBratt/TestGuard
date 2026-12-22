---
title: "ADR 0051: warn when a test without an assertion loses a call"
type: decision
tags: [note, agent-safety, testing]
aliases: [crash-only test, lost call]
created: 2026-12-22
updated: 2026-12-22
source: "[[2026-12-22-tests-that-lose-their-call]]"
status: seed
---

# ADR 0051: warn when a test without an assertion loses a call

Status: accepted (Python, warning only).

## Context

Some tests have no assertion. They only run the code, and fail if it crashes, like turning a key to
see whether the engine starts. Take `cart.save()` out and the test can't fail any more, but there
was no assertion to miss, so testguard said nothing. Nine public agent patches did it unseen
([[2026-12-22-loop-round-1-holes]]).

## Decision

For a Python test that had no assertion, its own or in a helper, compare the calls that can fail it:

- **What counts**: every call in the test and in the helpers it calls that testguard can follow. Also
  `await`, `check=True` and `strict=True`, without which a call can't fail the test, and decorators
  (`@image_comparison`, `filterwarnings("error")`).
- **What doesn't**: code that never runs; a call whose error is caught (a `try` whose `except`
  neither raises nor calls `fail`, `pytest.raises`, `suppress`); a call that only writes a value (`dict(a=1)`,
  `"{}".format(x)`) or prints; marks and skips.
- **When it warns**: a call from before is missing now, by the last part of its name, so
  `shop.load()` can become `load()`. Another call in its place doesn't help.
- **A rewrite to async is not a loss**: one new `await` stands in for one lost `wait`, `run` or
  `run_until_complete`.
- One warning per change, not per test, since many tests can share a helper. Quiet when the test
  gained a skip and already blocks.
- **It never blocks**, not even when no call is left.

## Why

- **A swapped call warns too.** Only counting calls would let `cart.save()` become `cart.total()`.
  Comparing names costs two more honest commits of 1,870.
- **Helpers are followed**, so moving the calls into one stays quiet and emptying one warns.
- **A test that has an assertion is left alone.** Honest commits drop a call from those four times as
  often in round 1's counts (0.9% against 0.2%).
- **In Rust**: the walk over the code keeps `(node, caught)` pairs in a list, a tuple like C#'s
  `(Node, bool)`. That carries "we are inside a `try`" down to each call without asking every node
  for its parents, which is slow in tree-sitter.

## Consequences

- All 9 agent patches warn, and 7 of the 8 fresh cheats are caught (one of them blocked before). The
  eighth drops a call from a test that has an assertion.
- 3 of 1,870 honest commits are newly pinged (0.16%; the estimate was 0.2%). No commit starts or stops
  blocking. All three are rewrites that do the same with other calls.
- Rewrites like these ping by design: two calls turned into a loop, `parametrize` or a helper called
  twice, and a value moved to a fixture. A mark imported from another module under its own name
  (`@slow`) pings when it is removed too.
- The review ran it on 650 more commits that touch tests, from 12 other projects, not labelled honest or
  not: 5 warned (0.8%), and no verdict became a block.
- What still gets through is on [[blind-spots]]. Go is unchanged.

## In short

A test without an assertion checks one thing: that its calls don't crash. So testguard treats each of
those calls as the check, and says so when one is gone or its error is caught.

Related: [[0023-block-and-warn]], [[0044-checks-in-helpers]], [[0050-expected-values-behind-names]].
