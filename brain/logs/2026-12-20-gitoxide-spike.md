---
title: 2026-12-20 gitoxide spike
type: log
tags: [note, agent-safety, rust]
date: 2026-12-20
created: 2026-12-20
updated: 2026-12-20
status: seed
---

# 2026-12-20 gitoxide spike

## Goal

Time-boxed: replace the hot git calls in the hook path with gitoxide and measure whether it
is worth it ([[roadmap]]).

## What was done

- `gix` now opens the repo, finds the merge base, reads base files and reads config.
- Windows full-repo median from about 200 to 150 ms; binary 6.7 to 15.7 MB; clean release
  build 23 to 43 s. All numbers in [[0032-gitoxide-in-the-hook-path]].
- Identical output on the 48 repos and both evals.
- Edge cases compared against main found a false block on main (`check` run from a
  subfolder), fixed here, and two ways to move the base that main already has, now on
  [[blind-spots]].

## Decisions (and why)

- Recommend keeping the partial change, not replacing `diff` and `ls-files`
  ([[0032-gitoxide-in-the-hook-path]]).

## Open questions / next steps

- Admino: merge (keep) or close (drop) the PR.
- Under 100 ms needs `diff` and `ls-files` in-process (ceiling 87 ms). Decide whether the
  target is worth that, or relax it for Windows.
- The two base-moving blind spots deserve their own ticket.

## Connections

- [[2026-12-20-windows-hook-time]]: the work before it
