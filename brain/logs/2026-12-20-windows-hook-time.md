---
title: 2026-12-20 Windows hook time
type: log
tags: [note, agent-safety, rust]
date: 2026-12-20
created: 2026-12-20
updated: 2026-12-20
status: seed
---

# 2026-12-20 Windows hook time

## Goal

The v0.1 gate "Windows hook time under 100 ms" ([[roadmap]]), timed on my home PC.

## What was done

- Measured main with `scripts/hook_time.py` on the 48 full repos: median 306-322 ms, slowest
  528-572 ms (two runs).
- Traced one run with `GIT_TRACE2_PERF` and timers: about 100 ms of git (nine processes in a
  row, about 25 ms each, and they queue even when started together) and about 85 ms of
  tree-sitter, bounded by the biggest file (59 ms for a 107 KB test file on one core).
- Git calls side by side, `cat-file` started first, three calls merged into one `rev-parse`,
  and a big file's five tree walks on five threads ([[0030-git-calls-side-by-side]]):
  median 191 ms, slowest 361 ms. `hook stop`: median 187 ms. All 48 outputs and both eval
  reports are identical to main's.
- Two of this repo's own tests failed on Windows on main: the approval test set only
  `XDG_DATA_HOME` (Windows reads `APPDATA`), and an import used only by a Unix-only test
  failed clippy. Both fixed.
- Afternoon, option 1 (fewer tree walks): a benchmark of each query pattern on 400 test files
  showed the walk over the tree, not the matching, is most of a query's cost. The four
  file-wide Go queries are now one joined query, one walk per file
  ([[0031-one-walk-per-file]]): median 205 to 196 ms on the same main (four runs each),
  output and both evals identical. A first try, running the skip query only on files that
  contain "skip", saved 7% of parse CPU and was dropped for the joined query, which covers it.

## Decisions (and why)

- No cache, daemon or new crate in this step: the gain came from not waiting, which needs only
  scoped threads ([[0030-git-calls-side-by-side]]).
- No new blind spot: nothing here changes what testguard sees.

## Open questions / next steps

- The rest of the gap: the raw parse, the per-test loop's queries and the `Places` walk on
  the parse side, and the git process starts, which only git inside the process (gitoxide)
  removes. Paused here at my request after the second PR.
- Real hooks call Git for Windows' `cmd\git.exe` launcher, about 9 ms slower per call than
  the `mingw64\bin\git.exe` that `hook_time.py` found from Git Bash.

## Connections

- [[0030-git-calls-side-by-side]]: the decision
- [[0031-one-walk-per-file]]: the joined query
- [[0019-hook-speed]]: the Linux-side work before it
- [[2026-12-17-windows-run]]: the first Windows timing
