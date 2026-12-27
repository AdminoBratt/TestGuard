---
title: 2026-12-27 README for the release
type: log
tags: [note, agent-safety]
date: 2026-12-27
created: 2026-12-27
updated: 2026-12-27
status: seed
---

# 2026-12-27 README for the release

## Goal

Step 4 after round 9 ([[roadmap]]): the README tells the truth about the first release.

## What was done

- Added the line Admino approved: testguard stops agents that take shortcuts, but it isn't a security barrier against one trying to get around it.
- Added a "small exam" section with the numbers of [[2026-12-27-small-exam]], tied to build `731fa84`. The wrong blocks are published as 22 (the stricter count, one is arguable).
- Corrected that log: 685 silent plus one commit that ran past 120 s (not 686 silent).
- The README mentions no other language than Python.

## Decisions (and why)

- The judge is not in the README: Admino chose "optional note, after the release". The first release has the optional fixer and no judge.
- Admino chose to fix the pytest-plugin blocks (10 of 22) before the release, so they only warn. The README says the exam numbers are from the build before that fix, and that a cheat hidden in a plugin project's own code would only warn. It is a separate PR; this README must merge after it, and its wording should be checked against what that PR built.

## Next steps

- If the plugin question is answered with a change, update the README's exam section to say which build the numbers belong to.
- Assess the first release, then Admino tags `v0.1.0`.

## Connections

- [[2026-12-27-small-exam]], [[roadmap]]
