---
title: 2026-12-20 Token trim
type: log
tags: [note, knowledge-management]
date: 2026-12-20
created: 2026-12-20
updated: 2026-12-20
status: seed
---

# 2026-12-20 Token trim

## Goal

Cut what loads into every Claude Code session, after an article on trimming Claude Code's
token overhead. Admino picked four of six proposed changes.

## What was done

- `CLAUDE.md` and [[working-preferences]] (imported into every session) went from 14.5 KB to
  10.8 KB, about 900 tokens less per session. Each rule now lives in one of them: `CLAUDE.md`
  keeps the operational rules, the preferences page keeps the why. The short restatement of
  `brain/CONVENTIONS.md` in `CLAUDE.md` was cut; it now points there.
- Outside the repo: the project memory was cut from 15.6 KB to 1 KB (standing rules kept, with
  their message ids), and Admino switched off unused claude.ai skills and removed the 21st.dev
  UI plugin.

## Decisions (and why)

- Not done: stop invoking ponytail by hand (it's his explicit rule) and RTK, a third-party
  output filter (it routes every shell command through a hook and can cut test-failure detail).

## Open questions / next steps

- None.

## Connections

- [[working-preferences]]: the page that was tightened
