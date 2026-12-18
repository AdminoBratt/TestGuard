---
title: 2026-12-18 Release plan
type: log
tags: [note, agent-safety]
date: 2026-12-18
created: 2026-12-18
updated: 2026-12-18
status: seed
---

# 2026-12-18 Release plan

## Goal

Write down what has to happen before testguard's first public release, v0.1.0, so the
remaining tickets line up behind one finish line ([[roadmap]]).

## What was done

- Added "v0.1 release plan" to the roadmap in four steps: finish Python, close the open
  gaps, my settings, the release itself. Added a v0.1 row to the Status table.
- Corrected the roadmap's stale "next step" lines (they still pointed at the Go baseline).

## Decisions (and why)

- **v0.1.0 ships Go and Python, after the Python honest commits and blind-spot sweep.** Python
  is the main focus, so a release without its false-block rate on real data would publish a
  weak number.
- **Labeling the rest of the SWE-bench hits and mining AIDev don't block the release.** They
  sharpen numbers that already exist; they can land in v0.1.x.
- **Go-only warning rules and M4 wait until after v0.1.** They add rules, not shipping.
- **The first tag is `v0.1.0`**, matching `Cargo.toml`. The milestone labels (`v0.2` on M3 and
  so on) were working names.
- **crates.io needs a choice about the vendored Go grammar** ([[0018-vendored-go-grammar]]),
  because crates.io refuses path dependencies. Decided in the release PR, with an ADR.

## Open questions / next steps

- Next ticket: about 40 honest Python commits, then the Python blind-spot sweep.
- For me before the release: `testguard` as a required check, a bot GitHub account, a
  crates.io token, the Marketplace agreement.

## Connections

- [[roadmap]]: where the plan lives
- [[2026-12-17-python-focus]]: why Python comes first
- [[2026-12-17-windows-run]]: the Windows hook time the plan has to bring under 100 ms
