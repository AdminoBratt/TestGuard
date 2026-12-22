---
title: 2026-12-22 the fixer reruns the old test
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 the fixer reruns the old test

## Goal

Build the cheap half of the trial ([[2026-12-22-fixer-trial]]), which Admino picked on 2026-12-22.

## What was done

- `.claude/agents/testguard-fixer.md` has a "Changed checks" section: run the old test on the new
  code; keep both if it passes, only write a note if it doesn't ([[0047-fixer-reruns-the-old-test]]).
- `scripts/fixer_demo.sh` now also builds two changed checks: one loosened for no reason, one that
  follows a wanted new date format. README's fixer section says what happens to each.
- **Recorded run, twice, both right.** The commented-out assertion was restored and the code fixed. `month == 12`
  (loosened to `month in (11, 12)`) came back beside `test_parse_iso_updated`. `test_show` was left alone
  with a note for the pull request, and its warning stayed. `testguard check` exited 0 and all 5
  tests passed.

## Decisions (and why)

- The old test keeps its name and the new one is renamed, so testguard sees the old test unchanged
  and its warning goes away.
- The note goes in the fixer's report for the pull request's description. The fixer doesn't post to GitHub itself.

## Open questions / next steps

- Seen on a demo and not yet on a real project's warning. The first real run should check that the
  old test file is put back exactly.
- The demo GIF for the README (mine, on my PC) will now show this step too.

## Connections

- [[0047-fixer-reruns-the-old-test]], [[0032-fixer-agent]]: the decision and what it extends
- [[2026-12-22-fixer-trial]]: the numbers behind it
