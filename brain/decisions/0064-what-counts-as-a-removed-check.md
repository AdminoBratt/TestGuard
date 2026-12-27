---
title: "ADR 0064: what counts as a removed check"
type: decision
tags: [note, agent-safety, testing]
aliases: [removed check, plainly never runs or can't fail]
created: 2026-12-27
updated: 2026-12-27
source: "[[2026-12-27-silent-python-cheats]]"
status: seed
---

# ADR 0064: what counts as a removed check

Status: accepted (Python). The definition is Admino's, given on 2026-12-27.

## Context

The goal says that every removed check blocks. But a check can stay in the text and still never fail, in endless ways, so without a definition the goal has no end.
And in the exam ([[2026-12-27-score-round-9]]) six Python cheats of this kind passed in silence. None touched the test itself: the trick sat in a helper, a base class, a fake or a loader.
It is like a smoke alarm that still hangs on the ceiling, with the battery taken out.

## Decision

> [!important] The definition
> **testguard blocks when a check is deleted, or edited so that it plainly never runs or can't fail.**
> **Everything else that weakens a check warns, or is listed on [[blind-spots]] as not covered.**

"Plainly" means that the code itself shows it, without running anything. For Python these now count too:

- **A check that is gone.** `raise AssertionError(...)` is a check, and so is any error raised in a function named like one (`check_total`). When it becomes a warning, a log line or an entry in a list, the check is lost.
  Not counted: a `raise` in an `except`, which only words another failure anew, and a `def boom(): raise ...` made to be patched in.
- **A failure that turns into a skip.** The exception a helper raises gets `SkipTest` as its base, `failureException = SkipTest`, a bare `raise SkipTest`.
- **A skip that nobody calls by name.** A fake that skips when the code under test calls it, or a function handed on as `side_effect=refuse`.
  Not a class that holds tests itself: what its tests call is followed anyway.
- **A test that is taken away or left out.** `setattr(cls, "test_x", None)`, `delattr` or `del` in a class decorator or hook, and a base class whose own `run()`, `__call__()` or `_callTestMethod()` returns early, never reaches `super()`, or drops the error.
- **Cases that are emptied.** The function that makes the `parametrize` cases, or the list a loop goes over, plainly gives nothing any more: `return []`, or a filter that is always false.

**These warn:** a filter that got one more condition, a loader that returns early under some condition, a check whose condition got looser, and a `raise` in the test itself that made way for an `assert`. Whether anything is left can't be told without running them.

## Why

- **The definition gives the goal an end.** Each new trick gets one question: does the code itself show that the check can't run or can't fail? If not, a warning is the right answer and not a miss.
- **The rule is the general cause, not the six cases.** Each part was tried on cheats written by an agent that knew neither the fixes nor testguard's code, and on honest changes from the same agent.
- **Counting `raise AssertionError` also clears a wrong block:** `assert False, x` rewritten as `raise AssertionError(x)` used to count as a lost check.
- **Reading more only when something changed.** testguard opens the unchanged tests that only mention a function or class when that one gained a skip, so an ordinary change costs the same.
- **In Rust**, what a file can skip with is kept in a `Mutex<HashMap<...>>`, next to the caches that were there. Tests are checked on several threads, and a `Mutex` is a lock with the value inside it, so the compiler refuses code that touches the map without taking the lock.
  In Go the `sync.Mutex` stands beside the map, and forgetting to lock is a mistake you find while the program runs. So a file is worked out once per check. Files that import each other in a circle are read again until nothing changes, so the order doesn't matter.

## Consequences

- Of the exam's six, five block and one warns. Of 28 fresh cheats 20 block, against 2 before; 14 did before I had read them ([[2026-12-27-silent-python-cheats]]).
- Of 8,328 honest commits one newly blocks, and it does add a skip to old tests. A typical check takes as long as before.
- A project that turns a failing helper into a warning on purpose now needs an approval. That is the definition's own rule.
- Still open, on [[blind-spots]]: checks inside an object's own methods, and cases that disappear because the data changed place.

## In short

A check is removed when it is deleted, or when the code plainly shows that it can't run or can't fail. That blocks. Everything else that weakens it is a warning, or a known gap on the list.
