---
title: 2026-12-22 Windows timing of main
type: log
tags: [note, agent-safety, rust]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 Windows timing of main

## Goal

The Go hook and the Python checks were last timed on Windows before today's changes
([[2026-12-20-windows-hook-time]], [[2026-12-22-speed-round-2]] said "Windows was not timed").
Time `main` at `504e2d1` on my home PC (Windows 10, Ryzen 5 3600X, 12 threads, Defender on) so the
numbers compare with the Linux ones. Measuring only: nothing in `src/` changed.

## What was done

- **Go hook:** `scripts/hook_time.py` on the 48 full repos, three runs, release build:
  **median 144, 146, 146 ms; slowest 298, 299, 295 ms** (was median about 150 to 196 ms, slowest
  361 ms on 2026-12-20). Still above the 100 ms goal, a little better than before.
- **Python checks on full repos:** 12 of the night-batch-6 projects, shallow clones (depth 40),
  the 5 newest first-parent commits that touch a `.py` file each, `testguard check <sha>^`
  in the checkout, one run each, wall clock. Scripts in the session scratchpad, clones in
  `C:\Users\nystr\tg-py` (outside OneDrive).

| Project | Python files | Median s | Slowest s |
| --- | --- | --- | --- |
| pytest | 274 | 0.43 | 0.56 |
| scikit-learn | 1,045 | 0.52 | 0.57 |
| pydantic | 3,166 | 0.60 | 1.07 |
| sympy | 1,610 | 0.63 | 1.76 |
| celery | 463 | 0.70 | 3.5 |
| mypy | 450 | 0.73 | 1.2 |
| matplotlib | 916 | 0.96 | 1.08 |
| django | 2,943 | 1.18 | 1.84 |
| pandas | 1,557 | 1.22 | 2.03 |
| airflow | 9,035 | 3.4 | 4.8 |
| home-assistant | 21,293 | 3.7 | 4.0 (21.8 once, see below) |
| transformers | 5,386 | 4.2 | 4.4 |

**All 60 checks: median 1.0 s, 90th percentile 4.0 s, slowest 21.8 s (4.3 s when run again).**
The Linux run of the same kind after the speed work had median 0.4 s, 90th percentile 1.6 s,
slowest 4.4 s on the 33-project set ([[2026-12-22-python-parse-cache]]). The projects differ
(these 12, today's commits), so this is a rough ratio, about 2 to 2.5 times slower, not a
like-for-like. 13 of 60 exited 1 (findings), none exited 2.

- **The one outlier:** home-assistant `6ee461b6` took 21.8 s the first time, 4.3 s on both
  reruns. The checkout had just rewritten thousands of files, so it is a cold file cache plus
  Defender, not testguard.
- **Where the time goes on the big repos (not profiled):** git is not it: on home-assistant
  `git ls-files` takes 0.22 s and `git diff --name-only` 0.11 s, against a check of 3.6 s. The
  rest is testguard reading and parsing Python, and it grows with the repo: a 21,000 file repo
  takes about 3.6 s with a one-file test change. A profile on Windows would come first before
  any change; the likely target is the read of every Python file in the repo, which a hook that
  runs on every edit pays each time.

## A mistake of mine that is also a finding

My first Python run set `core.autocrlf=false` after a default Windows clone (which checks out
CRLF). That left CRLF files on disk with a config that says none. Result: django, pydantic,
sympy, transformers and scikit-learn took 5 to 12 s and exited 1, and airflow took 70 to 122 s
and printed 183 lines, 88 of them "protected file was changed (CI config)" for `.github/` files
that no commit touched; `git status` said clean. With the config left at its default
(`true`, from Git for Windows) the same airflow commit took 4.8 s and exited 0. So the
first-run numbers were wrong and are dropped; the timings above are the rerun.

This is the line-ends note working as designed (protected file, equal text, different bytes,
[[2026-12-17-windows-run]]), but it is a false block with a large cost for anyone who turns
`autocrlf` off after cloning on Windows. It is the trade-off already on [[blind-spots]]
(the `autocrlf=true` hook script row), seen from the other side, so no new row.

## Decisions (and why)

- No fix in this thread, as asked: the Python time on the big repos is a profile away, and the
  Go hook is paused at my request ([[2026-12-20-windows-hook-time]]).
- One run per commit instead of best of three: the earlier 2-run pass showed first and second
  runs within 5% except for cold caches, which is the case a hook meets.

## Open questions / next steps

- Profile `testguard check` on home-assistant and airflow on Windows (3 to 4 s with a small
  change); decide if reading every Python file is needed for a one-file test edit.
- Go hook: still 145 ms against the 100 ms goal; the rest is git process starts and parsing
  ([[0033-gitoxide-in-the-hook-path]]).
- Numbers for the README: Go hook about 145 ms, Python median about 1 s and 90th percentile
  about 4 s on Windows.

## Connections

- [[2026-12-20-windows-hook-time]]: the Go figure this updates
- [[2026-12-22-speed-round-2]], [[2026-12-22-python-parse-cache]]: the Linux Python numbers
- [[blind-spots]]
