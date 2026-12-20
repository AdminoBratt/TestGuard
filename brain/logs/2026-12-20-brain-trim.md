---
title: 2026-12-20 Brain trim
type: log
tags: [note, knowledge-management]
date: 2026-12-20
created: 2026-12-20
updated: 2026-12-20
status: seed
---

# 2026-12-20 Brain trim

## Goal

Cut the parts of the brain that the project never used or that repeat another page, so
each thing lives in one place.

## What was done

- Removed the reading-notes setup: the empty `wiki/`, `sources/books/`, `sources/articles/`,
  `sources/raw/` and `inbox/` folders, the book, article and wiki-page templates, the
  `/brain-ingest` and `/brain-ask` commands, "Pages to write", and the [[CONVENTIONS]] sections
  on books, wiki pages and highlights. The checker no longer knows wiki, book or article pages.
- Removed the "Key decisions" list from [[project-hub]]: each line repeated an ADR or a log.
- Kept one list of logs, under "Recent logs" on [[index]]; the hub's and [[architecture]]'s
  copies are gone. The index points to `decisions/` instead of listing ADRs by hand (it had
  stopped at 0023).
- Removed the "Fixed" section of [[blind-spots]]: a fixed row is now deleted, and git history
  and the fix's fixture keep the record.
- Removed the three design and UI preferences from [[working-preferences]]: testguard has no screen.

## Decisions (and why)

- Admino picked these five cuts from a list of eight. Folding the hub into the roadmap,
  shrinking finished milestones and merging the cheating-case pages were left as they are.

## Open questions / next steps

- None.

## Connections

- [[index]]: now the one list of logs
