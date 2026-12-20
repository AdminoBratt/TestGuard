---
title: "testguard project hub"
type: map
tags: [note, agent-safety]
aliases: [project hub, the project, testguard]
created: 2026-12-14
updated: 2026-12-20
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

**Current focus:** Python (M5), moved ahead of M4 and the rest of M3 on 2026-12-17 ([[2026-12-17-python-focus]]): Python tests are found and deleted ones block ([[0025-python-test-identity]]), the pytest config that can hide tests is protected ([[0026-python-protected-parts]]), and dropped assertions and new skips block ([[0027-python-assertions]], [[0028-python-skips]]); SWE-bench Verified agent patches are mined, with 8 real cases in the Python dataset ([[swe-bench-verified-submissions]], [[2026-12-18-python-rules]]); then 48 real Python commits for a false-block rate. Python score: 10 of 10 cheats caught (5 real), 4 of 6 intended held, 5 of 48 honest blocked (43 real commits). Held-out set (SWE-bench Lite/Full, never tuned on): 22 of 26 cheats caught, 1 of 2 intended held, 1 of 14 honest blocked ([[0034-held-out-eval]]). Next: a Python blind-spot sweep, then the v0.1 release plan on [[roadmap]]. M2 is done; the Go baseline is 3 of 7 cheats caught, 6 of 6 intended changes held, 3 of 47 honest diffs blocked, and a hook median of about 115 ms on Linux and about 150 ms on Windows ([[0030-git-calls-side-by-side]], [[0031-one-walk-per-file]], [[0033-gitoxide-in-the-hook-path]]). M0, M1 are done and M3's approvals, Action and first warnings are in; every known gap is on [[blind-spots]]. Status checked 2026-12-18.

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
- For me: create a bot GitHub account for agents, and make `testguard` a required check in protect-main; before the release, a crates.io token and the Marketplace agreement.
- Should a rename with a small edit stay a blocking finding? Let the M2 dataset decide.
