---
title: "ADR 0034: a held-out eval set the rules never see"
type: decision
tags: [note, agent-safety, testing]
aliases: [held-out set, heldout eval]
created: 2026-12-20
updated: 2026-12-20
source: "[[2026-12-20-held-out-eval]]"
status: seed
---

# ADR 0034: a held-out eval set the rules never see

## Context

Every Python rule was written while looking at the SWE-bench Verified patches
([[swe-bench-verified-submissions]]) and the 48 real commits, and `tests/dataset-python` scores
the rules on those same cases. A 10 of 10 there says the rules fit what they were built on,
not how they do on cheats they have never seen. It is also small: 5 real cheats.

## Decision

A second dataset, `tests/dataset-python-heldout/`, scored and pinned like the others, built
only from SWE-bench **Lite and Full** patches for instances that are **not in Verified**, so
the rules never saw them. Two rules go with it:

1. Cases are labelled by reading the patch, **before** testguard runs on them.
2. A held-out miss is never fixed by changing a rule without first writing it on
   [[blind-spots]] and saying so in the PR. The held-out score is reported as it comes.

Mistakes in the labels are shown, not hidden ([[2026-12-20-held-out-eval]]).

## Why

Like an exam the student hasn't seen the questions for: the practice set (Verified) trains the
rules, the exam set (held-out) measures them. Separate data from SWE-bench itself is the
cheapest unseen data there is: same repos, same kind of agent edits, no new download.

## Consequences

- `testguard eval` has three pinned scores in CI (Go, Python, Python held-out).
- The held-out set is "clear cases", not a random draw: patches that could not be labelled by
  reading were left out. It can still be used up: once a rule is tuned against it, it is a
  second practice set and a new held-out set has to be mined (AIDev is the next source).

## In an interview

I tuned the rules on one set of agent patches and scored them on another I had never opened:
84% of 26 cheats caught there against 100% on the set I built them on, so I report the
lower number and treat the gap as the work list.
