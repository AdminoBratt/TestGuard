---
title: 2026-12-29 release build test
type: log
tags: [note, agent-safety]
date: 2026-12-29
created: 2026-12-29
updated: 2026-12-29
status: seed
---

# 2026-12-29 release build test

## Goal

`release.yml` had never run and CI never built macOS, so the first run would have been the v0.1.0 tag itself. Make it testable before tagging.

## What was done

- `release.yml` now also runs on `workflow_dispatch` and on pull requests that touch release.yml, `Cargo.toml` or `Cargo.lock`. Non-tag runs name archives `testguard-test-<target>`.
- `publish` has `if: startsWith(github.ref, 'refs/tags/v')` and the workflow's default permission stays `contents: read`, so PR and manual runs can't write a release.
- New smoke step per target: unpack the archive and run `--help`. It checks the usage text, not the exit code, because `--help` exits 2 by design (usage error, ADR 0001 fail closed). Extracts into a relative dir because Windows `tar` reads `D:\...` as a remote host.
- `fail-fast: false`, so one failing target doesn't hide the others.
- Runs on PR 192: Linux, Windows and x86_64 macOS built and passed the smoke step. The `x86_64-apple-darwin` binary runs on the arm64 macOS runner (Rosetta).

## Not proven by a PR run

- The `publish` job (the `gh release create` call, the `contents: write` permission, the artifact download) never runs off a tag. Its first real run is the v0.1.0 tag. If it fails, delete the tag and fix; nothing is public before the release is created.
- Whether the Action's download URLs match the asset names (`testguard-<tag>-<target>.tar.gz`) with a real tag.

## Open questions / next steps

- Admino approves PR 192 (protected file), then merge. Tag v0.1.0 comes after.

## Connections

- [[0036-release-binaries-and-action-download]]: the release workflow
- [[roadmap]]: v0.1 release plan, step 4
