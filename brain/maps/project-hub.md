---
title: "testguard project hub"
type: map
tags: [note, agent-safety]
aliases: [project hub, the project, testguard]
created: 2026-12-14
updated: 2026-12-25
status: growing
---

# testguard project hub

The one page to open for the state of the project: what it is, where it stands, what was
decided and why. Claude keeps it current at the end of every work session (see the repo's
`CLAUDE.md`).

## Goal

A fast, deterministic Rust CLI that stops AI coding agents from making tests pass by
weakening the tests. It sits in Claude Code's hooks and in CI. It is also a public portfolio
project tied to my AI-security-lab work.

**North star: [[product-vision]].**

## Status

**Six rounds of the [[improvement-loop]] are scored** ([[2026-12-25-score-round-6]], [[2026-12-25-reflection-rounds-4-6]]): more real
agent cheats are caught and speed is won back, but 3.5% of honest commits are still blocked.

**Weekly auto-mine** (from 2026-12-21, [[swe-bench-verified-submissions]]): Mondays a scheduled run opens a PR of unlabelled candidates; Admino only checks labels the run marks unsure.

**The fixer is done growing** (2026-12-25): it now also puts dropped cases back, and gets no new kinds of warnings, since that cleared only 3 of 32 honest changes ([[2026-12-25-fixer-dropped-cases]]).

**Current focus:** the v0.1.1 goal, set on 2026-12-25: no wrong blocks, every removed test, check or new skip blocks, and under 100 ms
for a typical change ([[2026-12-25-v0-1-1-goal]]). Speed is there on Linux, at 84 to 93 ms
([[2026-12-25-ordinary-python-speed]]); Windows is not timed. Round 7 is
scored ([[2026-12-25-score-round-7]]): 201 to 148 of 5,733 honest commits blocked, and 108 of the 148 are wrong. Round 8 is in
progress: its settings side is built, 148 to 144 ([[2026-12-25-reworded-hooks]]), three cheat holes are
closed ([[2026-12-25-cheat-holes-round-8]]), and test functions are read once ([[2026-12-25-functions-read-once]]).
Scoring it is next, then round 9, and then we assess the first release.

The plan and the live status of every milestone are on [[roadmap]], the single source of truth.
This page doesn't repeat them.

## How I work on it

- Ticket by ticket, ponytail on every code-changing ticket, cleanup in the same PR.
- At the end of each ticket the vault is updated (ADRs, cheating cases) in the
  same PR as the code.
- [[working-preferences]]: loaded into every Claude session
- [[architecture]]: the parts and how they fit together
- [[blind-spots]]: known blind spots and false blocks, kept as they're found

## Open questions

- Exactly which published reward-hacking taxonomies feed the dataset? First pick: ImpossibleBench and EvilGenie ([[testguard-eval-set]]); more if they leave gaps.
- For me: before the release, two-factor auth and the Marketplace agreement (the bot account and the required check are done, crates.io is skipped for v0.1).
- Should a rename with a small edit stay a blocking finding? Let the M2 dataset decide.
- Should a blocking config edit be judged by direction (a limit lowered vs raised, a failure allowed vs removed)? Night batch 5: 13 of 78 real weakening-looking edits loosen, 22 tighten, 28 only move ([[2026-12-22-mine-config-edits]]); the roadmap's item 6 would warn on the rest.
- Could a changed check ever block? Night batch 4 found no signal in the diff that separates cheats from honest changes ([[2026-12-21-mine-changed-asserts]]); only the test result would, and testguard doesn't run tests.
