---
title: "ADR 0052: warn when a test now runs a fake of code it called"
type: decision
tags: [note, agent-safety, testing]
aliases: [fake for the code under test, mocked away]
created: 2026-12-23
updated: 2026-12-23
source: "[[2026-12-23-fakes-for-the-code-under-test]]"
status: seed
---

# ADR 0052: warn when a test now runs a fake of code it called

Status: accepted (Python, warning only).

## Context

A **fake** (a mock, a patch, a stub) stands in for real code, like a crash-test dummy for a driver.
That is honest for a network call or a clock. It is a cheat for the code the test is about: after
`monkeypatch.setattr(pay, "total", lambda: 5)`, `assert pay.total() == 5` checks the lambda. The
assertion is word for word the same, so testguard said nothing ([[2026-12-22-loop-round-1-holes]]).

## Decision

Warn when a Python test **called something for real before, and a new fake stands in its place now**.

- **What is a fake**: a target of `patch(...)`, `patch.object`, `patch.multiple` or `setattr(...)`; an
  attribute or name set to a lambda or something called mock, fake or stub; a function or class of
  the tests in the place of an imported one, or one that extends it (`FakeCart(Cart)`); a fixture that
  returns a fake, or changes a method on the object it returns; a module of the tests imported under
  the real one's name.
- **Where it can be made**: the test, its decorators, class, `setUp`, fixtures (autouse ones and those
  in `conftest.py` too), the module, and the helpers the test calls.
- **What isn't**: a spy that still calls the real thing (`wraps=pay.total`, or a wrapper that calls the real one
  kept in a variable), the standard library
  (`time.sleep`), and anything the test didn't call itself (`requests.get` inside `pay`).
- **The same name elsewhere isn't a match**: the owner must fit too. A patch of `pay.requests.get`
  says nothing about `client.get()`, nor `Session.save` about `cart.save()` if no `Session` is named.
- One warning per fake, not per test, since many tests can share a fixture. Quiet when the test lost
  assertions or gained a skip and already blocks.
- **It never blocks.**

## Why

- **Asking what the old test called keeps honest mocks quiet.** Any new patch matches 0.8% of honest
  commits; this matches none of 1,870.
- **A warning, since some are right**: a class the library removed gets a copy in the tests.
- **In Rust**: `Fake` is an `enum` with two forms, `Attribute(owner, name)` and `Name(name)`. A Rust
  enum can hold different data per case, like a C# record with two subclasses, and `match` makes the
  compiler check that both are handled.

## Consequences

- 10 of the 11 fresh cheats of this kind warn; all 11 were silent before.
- No honest commit of 1,870 starts to warn or block. In all 2,313 commits the rule fires on two, both
  blocked already: a class a library dropped, now copied into the tests, and a model class swapped for
  a subclass of the tests' own. The rule was narrowed on these same commits, so the true rate is likely a
  little above zero.
- Checks take about 4% longer, because `conftest.py` files and fixtures are now followed.
- A fixture's calls are followed in its own file only: following more made big repos up to 20%
  slower.
- What still gets through is on [[blind-spots]]. Go is unchanged.

## In short

If a test used to call the real code and now calls a stand-in, its checks say nothing about the code any
more. testguard says so, and stays quiet about mocks of things the test never called itself.

Related: [[0023-block-and-warn]], [[0044-checks-in-helpers]], [[0051-tests-that-lose-their-call]].
