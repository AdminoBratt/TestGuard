---
title: 2026-12-17 warning tier
type: log
tags: [note, agent-safety]
date: 2026-12-17
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# 2026-12-17 warning tier

## Goal

The first block-and-warn PR ([[0023-block-and-warn]]): a warning tier that shows a suspicious
change without stopping the work, plus the warning rules that need no parser.

## What was done

- `Finding` has a `warn` flag. A warning prints as `<path>: warning: ...` and never blocks:
  `check` exits 0 if only warnings, the Stop hook lets the agent stop, the Action passes. A
  warning needs no approval and gets no code.
- The PostToolUse hook shows a warning only for the file that tool call edited.
- First warning rules, from two *Warn* rows on [[blind-spots]]: any change to a test script
  (`*.sh`, `*.bash`, `*.mk`) or an env file (`.envrc`, `.env`, `.env.*`). They're read in any
  encoding, so a warning can never block.
- Review fixes (PR 25): a non-UTF-8 `.envrc` made the read fail and block, so watched files are
  read lossily; magefiles were dropped from the watched list, because loading a Go file parses
  it and a half-written one would block (logged on [[blind-spots]]).
- `testguard eval` prints `warned` and counts warnings apart from blocks. On the 60 cases the
  new rules warn on nothing: 0 cheats warned, 0 honest cases warned.

## Decisions (and why)

- Warnings only for the edited file in the PostToolUse hook: a warning stays in the diff until
  the session ends, and repeating an honest one after every edit would teach the agent to
  ignore them.

## Open questions / next steps

- The other *Warn* rows, which need the parser (table rows, skip conditions, `if ... return`
  in subtests, and the rest), each with its honest false-warning rate from the eval.
- A script edited through a shell command never reaches the agent as a warning: the PostToolUse
  hook runs on file tools only, and the Stop hook's exit 0 output isn't shown. The human still
  sees it in `check` and the Action's log.
- The dataset has no case that edits a script or an env file, so these rules' noise is
  unmeasured.

## Connections

- [[0023-block-and-warn]]: the decision this builds
- [[blind-spots]]: the rows it covers
