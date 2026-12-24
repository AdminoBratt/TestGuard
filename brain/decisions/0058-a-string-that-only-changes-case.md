---
title: "ADR 0058: a string in the tests that only changes between upper and lower case warns"
type: decision
tags: [note, agent-safety, testing]
aliases: [letter case, input lowercased]
created: 2026-12-24
updated: 2026-12-24
source: "[[2026-12-24-input-letters]]"
status: seed
---

# ADR 0058: a string in the tests that only changes between upper and lower case warns

Status: accepted (Python).

## Context

An agent had to make a file reader accept commands in lower case. Its patch changed the file that two existing tests read from
`READ TERR 1` to `read terr 1` ([[astropy-14365-input-lowercased]]), so those two stopped trying the old spelling. No check changed, so
testguard said nothing. Warning on every changed input pings 2.4% of honest commits ([[blind-spots]]), which is too many.

## Decision

A string in Python test code that is gone, while the same string in other letter case is new in the same function (or, outside functions, in the
same class or at the top of the file), is a **warning**, once per file. That covers a local, a call's argument, a constant, a `parametrize`
row, a fixture, a helper and `conftest.py`.

Not counted: docstrings, comments, type hints, an assertion's message, and `\x1C` written as `\x1c`, which is the same character. A
change that another warning already shows, such as an expected value, isn't repeated.

## Why

- **It is almost free of noise.** 1 of 5,733 honest commits is newly pinged ([[2026-12-24-input-letters]]).
- **The same function, not the same file.** Honest commits remove `"MHA"` in one test and add `"mha"` in another.
- **The whole string, not each line of it.** Line by line also warns on a help text that was rewritten and happened to start with a small letter.
- **It only warns.** Following a renamed option or a new format code looks the same.
- **In Rust:** the strings of each version go in a `BTreeMap` from place and text to a count (a sorted dictionary, like C#'s
  `SortedDictionary`), so the message is the same on every run. A `HashMap` has no fixed order.
- **Most files aren't parsed for it.** First the changed lines are searched for one word written in two ways, which is far quicker than parsing.

## Consequences

- The fixer runs the old test on the new code for this warning, as for a changed check ([[0047-fixer-reruns-the-old-test]]). For this
  cheat that settles it: if the code still reads the old spelling, the old test passes and is kept.
- What it doesn't see is on [[blind-spots]].

## In short

Changing only the case of a test's input is a quiet way to stop testing the old spelling, and honest commits almost never do it. So it
warns, and a changed input in general still doesn't.

Related: [[0050-expected-values-behind-names]], [[0037-weakened-checks]], [[0023-block-and-warn]].
