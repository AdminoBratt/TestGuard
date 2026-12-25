---
title: "testguard project hub"
type: map
tags: [note, agent-safety]
aliases: [project hub, the project, testguard]
created: 2026-12-14
updated: 2026-12-25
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

**Round 3 is scored** ([[2026-12-23-score-round-3]]), with PRs 136 (loops with fewer rounds) and 137 (speed), both merged since with the same code: set-aside cheats 8 blocked, 8 warned, 16 silent (before 8 / 6 / 18), the same 84 of 1,933 honest commits blocked, 6 newly warned. Over three rounds testguard catches more, almost all as warnings, and pings 25% of honest commits (22% before). **Rounds 4 to 6 run in the new form** ([[improvement-loop]]): round 4 is scored ([[2026-12-24-score-round-4]]), round 5 is scored ([[2026-12-24-score-round-5]]: 15 of 17 real agent patches now warn, 7 of 14 unseen cheats, honest pings level); round 6 is ranked on real agent cheats ([[2026-12-24-real-agent-cheats]]): fix 1, plain tests in `test.py`, is built ([[2026-12-24-plain-tests-in-test-py]]); fix 2, comments that blame the tests and code that opens them, is built ([[2026-12-25-comments-that-admit-it]]); fix 3, speed, is built ([[2026-12-25-names-by-reach]]); round 6 is scored ([[2026-12-25-score-round-6]]: 16 of 28 unseen cheats caught, 7 before; honest pings level; the slow list 41% faster); the reflection on rounds 4 to 6 is in [[2026-12-25-reflection-rounds-4-6]]: more real cheats caught, speed won back, still a quarter of honest commits pinged; now a pause until I say go; status on [[roadmap]].

**Weekly auto-mine** (from 2026-12-21, [[swe-bench-verified-submissions]]): Mondays a scheduled run opens a PR of unlabelled candidates; Admino only checks labels the run marks unsure.

**The fixer is done growing** (2026-12-25): it now also puts dropped cases back, and gets no new kinds of warnings, since that cleared only 3 of 32 honest changes ([[2026-12-25-fixer-dropped-cases]]). Next is a pause until I say go.

**Current focus:** round 1 of the loop is ranked ([[2026-12-22-loop-round-1-holes]]); its fixes go one thread each: (1) warn on an expected value changed behind a name is built ([[2026-12-22-expected-values-behind-names]]); so is (2) on a test without an assertion that loses its call ([[2026-12-22-tests-that-lose-their-call]]); so is (3) on the code under test replaced by a fake ([[2026-12-23-fakes-for-the-code-under-test]]); round 1 is scored in [[loop-stats]] ([[2026-12-23-score-round-1]]); round 2 is ranked ([[2026-12-23-loop-round-2-holes]]): fix (1) test helpers that return a value, as a warning, is built ([[2026-12-23-helpers-that-give-a-value]]); so is (2) config edits that can't switch a test off, from block to warn ([[2026-12-23-harmless-config-edits]]); so is (3) the slow conftest.py edit ([[2026-12-23-fast-conftest-edits]]); round 2 is scored: all 13 helper cheats now warn, the other 84 of 97 did not move, honest blocks 72 to 55 of 1,930, one commit slower (PR 129); the loop's stop rule is not met ([[2026-12-23-score-round-2]]); round 3 is ranked ([[2026-12-23-loop-round-3-holes]]), its fixes go one thread each: (1) the helper warning also for a test that was edited is built ([[2026-12-23-helper-and-test-both-change]]); so is (2) a check lost from a fixture or teardown, as a block ([[2026-12-23-fixtures-that-lose-their-check]]); so is (3) a loop with a check that runs fewer rounds, as a warning ([[2026-12-23-loops-with-fewer-rounds]]); so is (4) the slowdown PR 129 gave one commit in 300 ([[2026-12-23-search-after-reach]]); round 3 is scored, with a reflection and the plan for rounds 4 to 6 ([[2026-12-23-score-round-3]]); round 4's cut of the "this check changed" warning is built, with a small gain ([[2026-12-24-fewer-changed-check-warnings]]), and the round is scored ([[2026-12-24-score-round-4]]); round 5, the real misses, is scored too ([[2026-12-24-score-round-5]]); round 6 is scored too ([[2026-12-25-score-round-6]]); next is what the reflection plans, under Status above, which comes before the older next steps below. Before it: the round 3 list of [[2026-12-22-mine-python-round-3]] (order on [[roadmap]]): item 1, tests testguard didn't see, is closed in [[2026-12-22-shared-test-classes]]; next is the valid annotation the Python parser rejects. It is part of the repeating cycle on [[roadmap]] (mine Python data, close holes, scores, speed, blind spots; pause at 16:00 on 2026-12-22 with a report; speed done in [[2026-12-22-speed-round-2]], the hole it found closed in [[2026-12-22-passed-on-skips]]), around closing the six cheapest evasions, one thread per item, in the order on [[roadmap]] ("Closing the six evasions"; item 1 done for Python in [[2026-12-21-weakened-checks]], item 5 in [[2026-12-21-hollow-assertion-functions]], item 2 as warnings for Python in [[2026-12-22-warn-on-source-cheats]], item 6 in [[2026-12-22-local-guard-bypass]], item 3 in [[2026-12-22-count-helper-checks]], item 4 as a warning in [[2026-12-22-shrinking-parametrize]]; next is item 1b), and cutting Python false blocks so testguard pings as rarely as possible (first fix in [[2026-12-21-moved-into-class]], held-out 0 of 24 blocked; new skip helpers in [[2026-12-21-mined-skip-helpers]]; next there: the ranked plan "Cutting honest pings" on [[roadmap]], from [[2026-12-21-mine-honest-python]]; the config part now covers Makefile, Travis and nox edits, [[2026-12-22-makefile-nox-travis]]), then the v0.1 tag (the speed fix that held it is done, [[2026-12-22-python-parse-cache]]). Done on 2026-12-20 ([[2026-12-20-session-end]]): the Python blind-spot sweep, gitoxide kept (Windows hook median about 154 ms), a Windows CI job, the fixer agent with its false-block hand-off, and a held-out Python set ([[0034-held-out-eval]]: 22 of 26 cheats caught, 1 of 14 honest blocked). Base classes are now followed through chains of modules and the held-out set reads 24 of 26 ([[2026-12-21-django-base-classes]]). Next: re-cut the other Python cases with the new cutter, label the leftover SWE-bench Verified hits, mine AIDev on my home PC, the README demo GIF and numbers, then the release (the release PR is open, [[2026-12-21-v0-1-release]]). The rest of block-and-warn waits until after v0.1; Go's score stays pinned in CI.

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

- Exactly which published reward-hacking taxonomies feed the dataset? First pick: ImpossibleBench and EvilGenie ([[testguard-eval-set]]); more if they leave gaps.
- For me: before the release, two-factor auth and the Marketplace agreement (the bot account and the required check are done, crates.io is skipped for v0.1).
- Should a rename with a small edit stay a blocking finding? Let the M2 dataset decide.
- Should a blocking config edit be judged by direction (a limit lowered vs raised, a failure allowed vs removed)? Night batch 5: 13 of 78 real weakening-looking edits loosen, 22 tighten, 28 only move ([[2026-12-22-mine-config-edits]]); the roadmap's item 6 would warn on the rest.
- Could a changed check ever block? Night batch 4 found no signal in the diff that separates cheats from honest changes ([[2026-12-21-mine-changed-asserts]]); only the test result would, and testguard doesn't run tests.
