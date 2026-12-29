---
title: 2026-12-29 release scan
type: log
tags: [note, agent-safety]
date: 2026-12-29
created: 2026-12-29
updated: 2026-12-29
status: seed
---

# 2026-12-29 release scan

## Goal

Check the whole project for v0.1.0 before Admino tags it: code, security, release path, first use, docs, speed, hygiene. A scan: no rules changed, nothing released.

## What was done

- Verdict: **ready, no blocker.** On main at 5f79ec4 (levels in): fmt, clippy, all Rust tests, pytest and the brain check pass; `cargo audit` finds no advisories; no secrets in the tree; workflows pinned with minimal permissions; the Action's checksum step is tested.
- First use as a stranger in a fresh repo: block, approval code, Stop and PreToolUse hooks, the `approve` refusal, all three levels, and odd input (binary or 20 MB test file, syntax error, no repo, bad base) all behave and fail closed. Twelve bypass probes (`assert True`, `or True`, a module skip mark, `pytest.ini -k`, a conftest that clears items, ...) each blocked or warned.
- The known failing test `a_clean_filter_cant_hide_a_python_edit` fails only where the container's `git` runs no filters; with `PATH=/usr/bin:$PATH` it passes.
- Found and fixed here: the README's first screen and GIF caption said a deleted test is blocked, but at the default `balanced` one to nine deleted tests only warn. The README now says so, and names the exam build by both its branch commit and its squash commit.
- The roadmap's `--json` line described a plan as if it shipped; reworded.

## Decisions (and why)

- Admino chose the wording fix over changing the default (via the coordinator, 2026-12-29).
- **Dry run of `release.yml` before the real tag (recommended, not built):** add `workflow_dispatch` and a `pull_request` trigger limited to `release.yml`, `Cargo.toml` and `Cargo.lock` to the workflow, gate the `publish` job on `startsWith(github.ref, 'refs/tags/v')`, and add a step that runs the built binary with `--help` on the native targets. Then all four builds (including both macOS targets) run without any release or public file. It edits a protected file, so Admino comments `testguard approve <code>` on that PR; nothing else is needed from him. A `v0.1.0-rc1` tag would also work but creates a public release that must be deleted.

## Open questions / next steps

- Admino: add a tag ruleset for `v*` and turn on immutable releases (repo settings; the cloud session can't see them).
- After the release: bump the Action pin in `testguard.yml` (protected file, needs his approve comment).
- Can wait: `testguard --version`, GitHub topics and homepage, stale branches (`AdminoBratt-patch-1` and three `claude/*`), the author email in the git history, `--json`.
- Not checked: Windows and macOS binaries, the Marketplace name rules, Actions policy and secret-scanning settings.

## Connections

- [[roadmap]]: release plan and status
- [[2026-12-29-final-exam]]: the numbers in the README
- [[2026-12-29-readme-gif]]: the GIF whose caption changed
