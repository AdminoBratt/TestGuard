---
title: 2026-12-21 release trim
type: log
tags: [note, agent-safety]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: evergreen
---

# 2026-12-21 release trim

## Goal

Read the whole repo before the `v0.1.0` tag and cut what a first visitor shouldn't meet.

## What was done

- Checked code, dependencies, scripts, data size, vendored files, docs and private info.
  No unused functions or dependencies were found, and the repo compresses to about 3 MB.
- Renamed the last section of every ADR to "In short" (also in `CLAUDE.md` and
  [[CONVENTIONS]]) and reworded the third audience on [[product-vision]].
- [[roadmap]]: removed the outdated "Next real step" and the "Next step" recap, which repeated
  the Status table; marked the bot account, the required check and the release PR as done.
- `CLAUDE.md` no longer says agents post as the owner.

## Decisions (and why)

- The owner picked text cleanups only, on a card. Logs, datasets, finished
  milestones and the mining scripts stay: each is linked, scored or run.

## Open questions / next steps

- Owner: turn on "Private vulnerability reporting" in the repo's security settings. It is off,
  so the report link in `SECURITY.md` leads nowhere.
- `requirements.txt` holds only comments, but `.github/workflows/tests.yml` installs it. Remove
  both together in the next workflow PR (the action pin bump after the tag).

## Connections

- [[roadmap]]: the v0.1 release plan this serves
- [[2026-12-21-v0-1-release]]: the release PR before it
