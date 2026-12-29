---
title: 2026-12-29 v0.1.0 as a pre-release
type: log
tags: [note, agent-safety]
date: 2026-12-29
created: 2026-12-29
updated: 2026-12-29
status: seed
---

# 2026-12-29 v0.1.0 as a pre-release

## Goal

Admino wants v0.1.0 labelled a pre-release, not production ready, until there is more data.

## What was done

- README status line says so in two sentences (one exam, nobody has used it on their own code yet).
- README install link moved from `/releases/latest` to `/releases`: GitHub's "latest" is the most recent non-prerelease, non-draft release (REST docs for "get the latest release"), so that link would 404 while v0.1.0 is the only release.
- Roadmap release steps record the decision. `release.yml` is unchanged; Admino ticks "Set as a pre-release" by hand.
- The Action downloads `releases/download/<tag>`, a fixed tag, so a pre-release does not affect it.

## Decisions and why

- Hand-tick instead of `--prerelease` in `release.yml`: no protected workflow edit before the tag.

## Next steps

- Admino tags v0.1.0 and edits the release (ticks pre-release, Marketplace box).
- Once there is a stable release, move the wording back to a normal status.
