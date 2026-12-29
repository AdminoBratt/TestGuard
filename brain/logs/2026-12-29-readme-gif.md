---
title: 2026-12-29 README GIF
type: log
tags: [note, agent-safety]
date: 2026-12-29
created: 2026-12-29
updated: 2026-12-29
status: seed
---

# 2026-12-29 README GIF

## Goal

Show what testguard does at the top of the README, so that someone who doesn't read code gets it in 20 seconds.

## What was done

- Added [testguard.gif](../../docs/testguard.gif) (960x540, 20 s, silent, loops, 5.1 MB) under the heading of the [README](../../README.md), with alt text for screen readers.
- The story: a machine ("code") leaks and its alarm ("test") rings. The agent throws the test away and says it's done. testguard compares before and now, blocks, and lets the agent through once the test is back and the leak is fixed.
- Later the same day, Admino asked for the name in the GIF to read "TestGuard" instead of "testguard"; the GIF and its alt text changed, the command and the README heading did not.

## Decisions (and why)

- Figures instead of code: Admino asked for it, after a first version that showed the real code and hook message.
- It is an illustration, not a recording of a real run, so the demo recording stays open on the [[roadmap]].
- The source of the animation is not in the repo; only the GIF is.

## Open questions / next steps

- Record a real run on Admino's PC.

## Connections

- [[product-vision]]: a developer deciding whether to trust it, who sees a demo GIF in the README
- [[roadmap]]: what is left of the demo
