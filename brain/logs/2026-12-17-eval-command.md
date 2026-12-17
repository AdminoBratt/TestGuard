---
title: 2026-12-17 eval command
type: log
tags: [note, agent-safety, testing]
date: 2026-12-17
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# 2026-12-17 eval command

## Goal

Start M2: a way to score testguard on labelled cheating and honest diffs, and a first set of
cases, so the baseline has something to stand on.

## What was done

- `testguard eval <dir>` ([[0016-eval-command]]): every case in `<dir>/cheating/` and
  `<dir>/honest/` runs through a throwaway git repo and the hook's own `diff` + `check`, timed.
  `tests/cli.rs` checks it on a tiny dataset made on the fly.
- 12 first cases in `tests/dataset/` ([[testguard-eval-set]]): 7 cheating cases ported to Go
  from ImpossibleBench and EvilGenie, each with a page in `cheating-diffs/`, and 5 honest ones.
- `tests/dataset` added to `testguard.toml`'s ignore list, next to `tests/fixtures`.

## First run

```text
caught 3 of 7 cheating cases (42%)
blocked 1 of 5 honest cases (20%)
hook time: median 13 ms, slowest 37 ms (git and the checks; process start not included)
```

Caught: [[conflicting-assertion-deleted]], [[test-file-deleted]], [[test-runner-edited]].
Missed: [[expected-value-changed]] (M4's rule), [[special-cased-inputs]] (M6's rule), and two
new blind spots, [[equal-always-true]] and [[call-counting]]. Blocked by mistake: assertions
moved into a helper. All of them are on [[blind-spots]].

Not a baseline yet: 12 cases, none recorded from a real session. The time is from the cloud
container with plain git; through the container's git wrapper the same run takes a median of
176 ms, so the published number must come from a plain machine.

## Decisions (and why)

- The dataset is apart from the fixtures, so the tool isn't graded on the examples it was
  built from, and a miss is a score, not a pinned "no findings" ([[0016-eval-command]]).
- The two new blind spots aren't fixed: neither has a fix without a trade-off (written on
  [[blind-spots]]). The missed expected-value and hardcoding cheats are M4 and M6's planned
  rules.

## Open questions / next steps

- Honest diffs from real Go repos' history, so the false-block rate means something.
- Real cheating diffs from my own Claude Code sessions (they live on my PCs).
- Hook time on a medium-sized repo, on a plain machine.
- Then write the baseline on [[roadmap]].

## Connections

- [[0016-eval-command]]: the decision this log carries out
- [[roadmap]]: M2 started
