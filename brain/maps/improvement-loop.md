---
title: Improvement loop
type: map
tags: [note, agent-safety, testing]
aliases: [loop, round workflow]
created: 2026-12-22
updated: 2026-12-22
status: growing
---

# Improvement loop

The standard way testguard gets better, agreed with Admino on 2026-12-22. One round is one
pass through the six steps below. The numbers of every round go in [[loop-stats]]. The loop
repeats until Admino says to stop (his word replaces the old rule "stop after two rounds with
no common hole"). Status lives on [[roadmap]]; this page is only the method.

## One round

1. **Mine** Python projects testguard hasn't seen (new projects every round, never a re-used set).
2. **Attack:** an agent tries to cheat past the current version.
3. **Rank** what turned up by how common it is and how much honest work a fix would block.
4. **Fix** the top two or three, one PR each, each rule tested on honest commits before it merges.
5. **Review:** a separate agent tries to break each fix before it merges.
6. **Score** the round: add a row to [[loop-stats]], write the log, update [[blind-spots]], stop.

## Keep

- Mining new projects, reviewers that attack the fix, the [[blind-spots]] page, and testing
  every rule on honest commits before it merges.

## Added

- **One scorecard per round** in [[loop-stats]]: cheats blocked, honest commits blocked, speed on
  Linux and Windows, new holes found.
- **Fresh, unseen cheats each round.** The held-out set sat at 42 of 53 all day because nothing
  new went into it; a score that can't move says nothing. New cheats from step 2 are added to
  the dataset as cases ([[datasets]]) and the held-out score is re-pinned.
- **A rule that blocks more honest work than it's worth only warns.**
- **Mutation testing**, only if a trial shows it finds holes the attack step doesn't. Until a
  trial says so, it isn't part of the loop.
- **Fewer things at once.** Parallel PRs kept conflicting and the usage limit was hit twice, so
  a round runs one fix at a time and a thread does one PR.

## Related

- [[loop-stats]]: the numbers, one row per round
- [[roadmap]]: milestone status
