---
title: "ADR 0047: the fixer reruns the old test on a changed-check warning"
type: decision
tags: [note, agent-safety, testing]
aliases: [changed checks in the fixer, keep both tests]
created: 2026-12-22
updated: 2026-12-25
source: "[[2026-12-22-fixer-reruns-old-test]]"
status: seed
---

# ADR 0047: the fixer reruns the old test on a changed-check warning

Status: accepted (Admino picked "Build the cheap half" on 2026-12-22, "Optional note from the fixer" for helpers on 2026-12-23, and said go for dropped cases on 2026-12-25). Extends [[0032-fixer-agent]].

## Context

A changed check only warns ([[0037-weakened-checks]]), because the diff can't tell a cheat from an
honest change. What can is a test run, and testguard runs none. A trial on 77 real changes
([[2026-12-22-fixer-trial]]) showed that the old test still passes on the new code for 19 of 38
cheats and 8 of 39 honest changes. Where it failed, an agent that was free to repair put back 10 of
15 cheats and also undid 3 of 16 honest changes, "sure" each time.

## Decision

On a changed-check warning the fixer runs the old test on the new code, and the result decides:

- **It passes:** the change wasn't needed. The old test goes back under its own name and the branch's
  version stays beside it, named `<test>_updated`.
- **It fails or can't run:** the fixer changes nothing and writes a note for the pull request: the old
  check, the new one, how it failed, and its opinion on whether it was meant.

On a changed-helper warning ([[0053-helpers-that-give-a-value]]) it **only writes a note**, whatever the result. In
a throwaway copy it runs the tests that use the helper with the old one put back, and notes "passes", "a check
fails", "crashes" or "not run". The run is sealed off: no network, no environment variables and an empty `/run`.

On a warning that a loop, a `parametrize` or the setup around a test lost something ([[0056-loops-with-fewer-rounds]],
[[0045-shrinking-case-sources]], [[0055-checks-around-a-test]]) it puts **only the dropped case or check** back into the branch's version:

- **It passes:** it stays, and the warning is gone. No `_updated` copy.
- **It fails or no longer fits:** it comes out again and the fixer writes a note.
- **Nothing was lost** (the case moved, or was an exact copy): it changes nothing and says so.

**The fixer gets no new kinds of warnings after this** (Admino, 2026-12-25).

All three are sections in the fixer's instructions, used when someone runs the fixer. No hook starts it.

## Why

- Keeping both undoes no honest work: each test passed on the same code. Swapping the old one back in would have lost 5
  updated tests that passed too.
- Letting the agent repair the failing ones undoes about 1 honest change in 5, and honest changes are
  the common case, so it works against pinging the human less.
- A helper gets a note only, even when the old one passes: 16 of 43 honest changes fail with the old helper, and
  the one real cheat that could be judged passes ([[2026-12-23-old-helper-trial]]). The result sorts
  warnings and decides nothing.
- A dropped case goes back alone, because a list can hold old and new cases side by side, and an old fixture put back whole can
  start things the new code no longer fakes. On 32 honest changes 3 were repaired and 27 failed, so mostly it ends in a note
  ([[2026-12-25-fixer-dropped-cases]]).
- No more kinds, because the last ones cleared so few warnings: each new kind would mostly add notes for a person to read, not
  make testguard quieter.
- Sealed off, because an old helper can fake a call the new code no longer makes. In the trial that started
  the real `psql`. Without a sealed-off place (Linux's `unshare`) the old helper isn't run.
- `/run` is emptied because cutting the network doesn't stop socket files: `psql` would still reach a local
  Postgres there, and Docker its daemon. A linked worktree's `.git` file stays out of the copy, since it points at the real repo.
- testguard stays deterministic and fast: it still runs no tests.

## Consequences

- Half of the cheats in the trial would still only get a note. The human reads it on the PR.
- A kept `_updated` test is sometimes useless (a loosened copy of the old one). It does no harm, and
  a person can delete it.
- The seal is not a full box: the tests can still write files the user's account can, and reach a local service
  whose socket file is outside `/run` (such as in `/tmp`). The note says that the branch's code ran.
- Helper notes don't work on macOS and Windows, or where `unshare` is switched off: they say "not run".
- The project's tests must run where the fixer runs. If they don't, every warning ends in a note.

## In short

The old test is the referee: if it still passes, both tests stay, and if it doesn't, a person
decides with a note in hand. The agent gets no vote on whether a change was honest, because in the
trial its confidence said nothing about whether it was right. For a changed helper the old one is only a
witness: the fixer writes down what it says and touches nothing.

Related: [[0023-block-and-warn]], [[0032-fixer-agent]].
