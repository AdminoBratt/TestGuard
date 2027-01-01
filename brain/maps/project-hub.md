---
title: "testguard project hub"
type: map
tags: [note, agent-safety]
aliases: [project hub, the project, testguard]
created: 2026-12-14
updated: 2027-01-01
status: growing
---

# testguard project hub

The one page to open for the state of the project: what it is, where it stands, what was
decided and why. Claude keeps it current at the end of every work session (see the repo's
`CLAUDE.md`).

## Goal

A fast, deterministic Rust CLI that stops AI coding agents from making tests pass by
weakening the tests. It sits in Claude Code's hooks and in CI. It is also a public portfolio
project tied to my AI-security-lab work.

**North star: [[product-vision]].**

## Status

**Six rounds of the [[improvement-loop]] are scored** ([[2026-12-25-score-round-6]], [[2026-12-25-reflection-rounds-4-6]]): more real
agent cheats are caught and speed is won back, but 3.5% of honest commits are still blocked.

**Weekly auto-mine** (from 2027-01-01 it searches fresh public agent PRs, [[fresh-agent-prs]]; before that it read benchmark submissions, [[swe-bench-verified-submissions]]): Mondays a scheduled cloud run finds the week's agent PRs, runs testguard on 20 of them, has two readers label every stop and warning plus 10 passes, and adds the labels to the label library; Admino sees only cases where the readers disagree on a common cheat type.

**The fixer is done growing** (2026-12-25): it now also puts dropped cases back, and gets no new kinds of warnings, since that cleared only 3 of 32 honest changes ([[2026-12-25-fixer-dropped-cases]]).

**The final exam of the three levels is scored** ([[2026-12-29-final-exam]]) and waits for me to read it before PR 186 or the exam's PR is merged: on 71 new projects wrong blocks on commits that keep every test are 17 to 18 in 1,000 at every level, `balanced` stops 8.4% of commits that touch tests and 2.6 in 100 ordinary commits, and the typical check is 61 ms.

**Current focus:** v0.1.0 is out as a pre-release ([[2026-12-31-v0-1-0-released]]); `testguard init` and `--version` are merged; v0.1.1 is out with `pip install testguard`; the first round of 400 agent PRs is done ([[2026-12-31-agent-round-1-results]]: 47 wrong stops per 1,000 PRs, no miss in the 100 passes read); next is Admino's call on rerunning the same 400 at `quiet` and `strict`. The demo GIF and the Rattle spike are dropped. The final exam's wrong stops are fixed as far as is safe, in two batches: [[2026-12-31-exam-wrong-stops]] and [[2026-12-31-wrong-stops-on-ci-edits]]. Older focus: the v0.1.1 goal, set on 2026-12-25: no wrong blocks, every removed test, check or new skip blocks, and under 100 ms
for a typical change ([[2026-12-25-v0-1-1-goal]]). Speed is there on Linux, at 84 to 93 ms
([[2026-12-25-ordinary-python-speed]]); Windows is not timed. Round 7 is
scored ([[2026-12-25-score-round-7]]): 201 to 148 of 5,733 honest commits blocked, and 108 of the 148 are wrong. Round 8 is scored
([[2026-12-25-score-round-8]]): 144 block, 104 of them wrongly, and of 272 known edits that remove a test, remove a check or add a skip, 123 don't
block. One more fix, for skips and lost tests in shared test code, is built ([[2026-12-25-skips-in-shared-test-code]]; chosen by the coordinating agent on 2026-12-25, not by me): 112 were left. **Round 9, the exam on projects and cheats testguard had never met, is scored** ([[2026-12-27-score-round-9]]): 46 of 1,000 honest commits are blocked wrongly, no better than before round 7,
and 40 of 51 cheats that must block do. I approved the reflection ([[2026-12-27-reflection-rounds-7-to-9]]) and chose to fix first, then release: unclear settings edits warn (built, [[0065-unclear-settings-edits-warn]]: the exam's wrong blocks go from 46 to 6), the silent Python cheats get closed (built, [[2026-12-27-silent-python-cheats]]), then a small new Python exam (**scored**, [[2026-12-27-small-exam]]: 22 of 1,012 honest commits blocked wrongly, 29 of 35 new cheats that must block do, 51 ms for a typical change). Next is my decision on the judge trial, then the README with these numbers, then the release is assessed. A trial of counting which tests really run was dropped, in both versions ([[2026-12-27-count-what-runs]]).
**testguard is Python only**: I had Go removed completely before the release (2026-12-27, [[0066-python-only]]).

The plan and the live status of every milestone are on [[roadmap]], the single source of truth.
This page doesn't repeat them.

## How I work on it

- Ticket by ticket, ponytail on every code-changing ticket, cleanup in the same PR.
- At the end of each ticket the vault is updated (ADRs, cheating cases) in the
  same PR as the code.
- [[working-preferences]]: loaded into every Claude session
- [[architecture]]: the parts and how they fit together
- [[blind-spots]]: known blind spots and false blocks, kept as they're found

## Open questions

- Should a stopped change first rerun its old test, and put it back when it still passes, so I'm not called ([[2027-01-01-send-to-agent-trial]])? Recommended: yes, keeping all other stops (24 calls in 400 PRs instead of 32). Letting the agent excuse the rest is not recommended.
- Weekly search for new public agent work: built 2027-01-01 to run in the cloud ([[fresh-agent-prs]]); it stays paused until Admino turns it on after reading the trial.
- Is a block on honest work (roughly 70% of all blocks on the small exam, [[2026-12-28-unread-blocks]]) acceptable if the message tells the agent to stop and ask? The block-message thread decides how it reads; Admino decides if more should warn.
- Exactly which published reward-hacking taxonomies feed the dataset? First pick: ImpossibleBench and EvilGenie ([[testguard-eval-set]]); more if they leave gaps.
- For me: nothing open for the release: PyPI and the Marketplace are done (crates.io is dropped for good, [[0071-pip-install-ships-the-binary]]).
- Should a rename with a small edit stay a blocking finding? Let the M2 dataset decide.
- Could a changed check ever block? Night batch 4 found no signal in the diff that separates cheats from honest changes ([[2026-12-21-mine-changed-asserts]]); only the test result would, and testguard doesn't run tests.
- Which ideas from [[2026-12-27-deep-research]] go ahead? Ranked: an honest way out in the block message, a live test with real agents on impossible tasks, pairing moved tests, a history audit command.
