---
title: 2026-12-20 Windows CI job
type: log
tags: [note, knowledge-management]
date: 2026-12-20
created: 2026-12-20
updated: 2026-12-20
status: seed
---

# 2026-12-20 Windows CI job

## Goal

Run the tests on Windows in CI, so the two Windows-only failures found by hand (PR 39) can't
come back.

## What was done

- Added a `windows` job to `.github/workflows/tests.yml`: `windows-latest`, the checkout action
  pinned to the same SHA, the toolchain from `rust-toolchain.toml`, then `cargo test`.
  `cargo test` already includes the fixture suite and the pinned eval scores, so no extra step.
- The tests already pin `core.autocrlf=false` in their temp repos and set `APPDATA` for the
  approval store, so no test changes were needed.

## Decisions (and why)

- No `cargo fmt` or `clippy` on Windows: they give the same result as on Linux.
- No cache and no matrix: one extra job is the smallest thing that covers the gap.

## Open questions / next steps

- The PR edits a workflow (protected), so it needs Admino's `testguard approve` comment.
- If the first Windows run fails, the failure is a real Windows bug to fix in this PR.

## Connections

- [[roadmap]]: the "Windows CI job" item under the v0.1 gaps
