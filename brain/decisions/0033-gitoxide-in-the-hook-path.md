---
title: "ADR 0033: gitoxide for repo open, merge base, base files and config"
type: decision
tags: [note, agent-safety, rust]
aliases: [gitoxide spike, gix]
created: 2026-12-20
updated: 2026-12-20
source: "[[2026-12-20-gitoxide-spike]]"
status: seed
---

# ADR 0033: gitoxide for repo open, merge base, base files and config

## Context

On Windows each git process costs about 25 ms, and the hook started six or more
([[0030-git-calls-side-by-side]]). That left the median at about 196-206 ms against a target
of 100 ms. This was a time-boxed spike: does gitoxide (the `gix` crate, git written in Rust)
inside the process pay for its size?

## Decision

Recommendation: **keep partial**. Admino decides by merging or closing this change.

`gix` 0.91 (features `sha1`, `revision`, `index`) replaces four git processes: `rev-parse`
(top level, index path, HEAD), `merge-base`, `cat-file --batch` (the base files) and
`config --get-regexp`. Still git processes: `diff` (by content), `ls-files -v` (flags and
untracked files), `ls-files --ignored`, and the rare `grep`, `check-attr`, `hash-object`.

## Numbers

Windows 10, Ryzen 5 3600X, Defender on, 48 full repos, `scripts/hook_time.py`, 2026-12-20.
PRs 71 and 72 added two `rev-parse` calls to find the base and `--no-replace-objects` to every
git call, which cost main about 40 ms; the gix path pays neither, so the gap grew.

| | main | this change |
| --- | --- | --- |
| Median, from Git Bash | 196-206 ms (244 ms after PRs 71 and 72) | 150-154 ms |
| Slowest, from Git Bash | 369-372 ms (426 ms after PRs 71 and 72) | 330-334 ms |
| Median / slowest, from PowerShell (`cmd\\git.exe`) | 208 / 380 ms | 157 / 332 ms |
| Clean release build (12 threads) | 22.8 s | 43.3 s |
| Binary | 6.7 MB | 15.7 MB |
| Packages in `Cargo.lock` | 33 | 145 |

- Output is identical on all 48 repos (exit code, stdout, stderr) and on both evals
  (verdicts; times differ).
- **Ceiling for the rest:** with the three remaining git calls stubbed out (their answers
  handed in), the median was 87 ms (slowest 210 ms) with the same output on all 48. The stub
  did none of their work, so a real replacement lands above that.
- Linux was not timed. git starts cheaply there, so expect little gain for the same size.

## Where it behaves differently from main

- **Run from a subfolder, `check` is now right.** main pointed `git diff` at a missing index
  there and reported every test as deleted (a false block). A test in `tests/cli.rs` pins it.
- A base that doesn't exist, or a repo with no commit, still blocks, with another message.
- With several merge bases (criss-cross merges) gix may pick another one than git. Not tested.
- git refuses a repo owned by another user; gix opens it, and the git calls that remain
  still refuse.
- The base is a branch before a tag of the same name, and replace objects are off, as in
  PRs 71 and 72; `tests/cli.rs` runs that test against this code too.
- Also checked the same on both: sparse checkout, filters in `config.worktree` and in
  included files, system-level LFS config, shallow clone, linked worktree,
  `--assume-unchanged`, packed objects.

## Why not adopt fully or drop

- **Fully** means redoing in Rust what `git diff` and `ls-files` decide: line-end and filter
  conversion, file modes, symlinks, submodules, ignore rules. A mismatch there is a way to
  hide an edit, in the one tool meant to catch hidden edits. It is the only route seen so far
  to under 100 ms, so it is a separate, larger ticket if that target stays.
- **Drop** gives up 45-50 ms (about a quarter) on every Windows hook run.

The cost of keeping: more than twice the binary, about 20 s more for each clean build (the
GitHub Action builds from source on every run), and about 110 more packages to trust.

Rust choices:

- **`gix::Repository` isn't `Sync`**, so it stays on the main thread; only the git processes
  run on scoped threads. In Go terms: don't share it between goroutines, and here the
  compiler enforces that.
- **`Blobs<'r>` borrows the repository** (`&'r gix::Repository`): the lifetime says the cache
  of base files can't outlive the repo it reads.
- **`std::path::absolute`**, not `canonicalize`: gix gives paths relative to the current
  folder, and on Windows `canonicalize` returns `\\\\?\\` paths that git can't use.

## In an interview

On Windows my hook spent its time starting git processes. I replaced the four that only read
the repository with gitoxide, got 25% off the median with identical output on 48 real repos,
and measured the ceiling of replacing the rest before deciding not to: that part decides what
counts as changed, so a subtle mismatch would be a security hole, not just a bug.

Related: [[0030-git-calls-side-by-side]], [[0001-fail-closed]].
