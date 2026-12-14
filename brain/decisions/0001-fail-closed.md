---
title: "ADR 0001: fail closed"
type: decision
tags: [note, agent-safety]
aliases: [fail closed]
created: 2026-12-14
updated: 2026-12-14
source: "[[2026-12-14-set-up-project]]"
status: seed
---

# ADR 0001: fail closed

## Context

testguard parses test files to compare them. Sometimes a file won't parse: a syntax error
mid-edit, an odd construct the grammar doesn't know, or an agent deliberately writing
something unparseable.

## Decision

If a changed test file can't be parsed, that is a blocking finding. testguard never guesses
and never passes silently.

## Why

A smoke alarm that stays quiet when its sensor breaks is worse than none. If parse errors
passed, the easiest cheat would be to break a test file's syntax. Blocking costs a human a
moment; passing silently costs trust in the whole tool.

## Consequences

- A broken test file blocks the Stop hook until it parses. That is also the right outcome:
  broken tests can't pass anyway.
- Grammar gaps become false blocks, which the dataset in M2 will surface.

## In an interview

A guard that fails open has a bypass built in. testguard treats "I can't tell" as "no".

Related: [[0004-pure-core-io-at-the-edges]] (where the parse error turns into a finding),
[[architecture]].
