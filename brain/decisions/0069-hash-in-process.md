---
title: "ADR 0069: approval keys are hashed in the process"
type: decision
tags: [note, software-engineering, testing]
aliases: [in-process hash]
created: 2026-12-28
updated: 2026-12-28
source: "[[2026-12-28-hash-in-process]]"
status: seed
---

# ADR 0069: approval keys are hashed in the process

Status: accepted (Admino, 2026-12-28: "go ahead"). Changes one detail of [[0020-approvals]].

## In short

Each finding's key used to start a `git hash-object --stdin` process. It is now computed in the process by `gix::objs::compute_hash`, which gives the same value. A commit that removes many tests is 3 to 8 times faster, with byte-identical output.

## Context

A commit starts one `git` per finding: 626 starts for 200 deleted tests, 801 of 2,426 for 800 deleted tests were `hash-object`. At 1 to 4 ms each on Linux (about 25 ms on Windows, [[0033-gitoxide-in-the-hook-path]]) that was most of the time on big commits.

## Decision

`approvals::hash` calls `gix::objs::compute_hash(Sha1, Blob, bytes)`. `gix` is already a dependency with the `sha1` feature, so nothing new is added.

## Consequences

- 350 / 700 / 1,400 / 2,800 deleted tests: 0.55 / 1.13 / 2.38 / 5.31 s before, 0.07 / 0.16 / 0.47 / 1.54 s after (Linux, 4 cores, output identical, sha256 compared).
- A commit now starts three git processes whatever the number of findings.
- SHA-1 is hard-coded. testguard does not open SHA-256 repositories at all ("Repository configuration could not be loaded"), so nothing is lost; if that support is added, the hash kind must come from the repository.
- **In Rust:** the 25-line spawn-and-pipe function (with its writer thread) becomes one expression, and the `Result` stays so a failure still fails closed.
