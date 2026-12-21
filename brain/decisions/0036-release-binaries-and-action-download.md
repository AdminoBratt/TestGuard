---
title: "ADR 0036: release binaries, and the Action downloads one"
type: decision
tags: [note, software-engineering, rust]
aliases: [release workflow, prebuilt binaries]
created: 2026-12-21
updated: 2026-12-21
source: "[[2026-12-21-v0-1-release]]"
status: seed
---

# ADR 0036: release binaries, and the Action downloads one

## Context

The Action compiled testguard from source on every PR run: minutes of build time for every
user, and a rustup download of the pinned toolchain each time. crates.io is skipped for v0.1
(the name is taken, [[2026-12-21-v0-1-gap-review]]), so users had no install path but a clone.

## Decision

- `.github/workflows/release.yml` runs when a `v*` tag is pushed. It builds `--release --locked`
  on GitHub's Linux, macOS (both Apple silicon and Intel, the latter cross-built) and Windows
  runners, packs each binary with the licences and README into a `.tar.gz`, writes a `.sha256`
  file, and a final job creates the GitHub release with `gh`. Only that job has `contents:
  write`. Third-party actions are pinned to a commit.
- `action.yml` has a `version` input (default: the tag the action is released under). Its first
  step picks the archive by `runner.os` and `runner.arch`, downloads it with `curl`, compares
  its SHA-256 with the published file, and unpacks it. Any failure stops the job: no fallback
  to building from source, no pass without a binary ([[0001-fail-closed]]).
- Users pin the action to the tag or its commit, so the binary is pinned with it.
- Install for people: download the archive, or `cargo install --locked --git`.

## Why

Simple tools first: `curl`, `tar` and `sha256sum` are on every runner, so no new action or
dependency. A cross-build on one macOS runner avoids a second, deprecated Intel runner. One
`.tar.gz` for all systems means one unpacking line (Windows runners ship `tar`).

## Consequences

- The checksum file sits next to the archive, so it catches a corrupted or truncated download,
  not a compromised release; that is what pinning the action to a commit protects against.
- A release must exist before the action can run at that tag: the tag is pushed first, then
  the action's `version` default already names it, so the release PR sets it to `v0.1.0`
  before the tag. Bumping `version` is part of every release.
- `tests/test_action_install.py` runs the step's own script against a fake `curl`, for a
  matching and a mismatching checksum.
- Not done: Linux arm64 and musl builds, signing, the crates.io publish.

## In an interview

I removed a build-from-source step that cost every user minutes per PR and replaced it with a
checksummed binary download, tested with a fake `curl`. It fails closed: if the binary can't
be fetched or verified, the check fails rather than passes. No new dependencies; the tools were
already on the runners.
