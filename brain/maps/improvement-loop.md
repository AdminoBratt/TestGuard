---
title: Improvement loop
type: map
tags: [note, agent-safety, testing]
aliases: [loop, round workflow]
created: 2026-12-22
updated: 2026-12-25
status: growing
---

# Improvement loop

The standard way testguard gets better, agreed with Admino on 2026-12-22. One round is one pass
through the steps below. Rounds 1 to 3 ran in an older form; Admino changed it on 2026-12-24 after the
reflection in [[2026-12-23-score-round-3]], which holds the reasons and the plan for rounds 4 to 6. The numbers
of every round go in [[loop-stats]], status lives on [[roadmap]], and this page is only the method. The loop
runs until Admino says stop, or until a pause Admino asked for.

## Three limits every round keeps

1. **Quiet:** the share of honest commits that get any message, warning or block, may not go up over a round. The builds before and after
   the round are compared on the same commits, since the test set grows. A new rule that pings more has to be paid for by a cut in the
   same round; room won in an earlier round doesn't count. If it can't be paid for, the trade-off goes on [[blind-spots]].
2. **No lost cheats:** a cut may not move any known cheat down a level (block, warn, silent). That covers the fixed test set and the pinned
   and held-out sets.
3. **Speed:** a fix PR may not make any commit on the slow list, or the total of the list, more than 10% slower than `main` before it, and never
   more than 10% slower than the build of 2026-12-24 (`4d8d3a8`). The second part stops small steps from adding up. Timed one at
   a time, best of 8, builds in turn, on an idle machine. The time of `833361f`, from before round 1, is shown beside it.

The slow list: openai-agents-python `f16f5328a`, music-assistant `90e315582` and `743db27c4`, peft `bf1ff3a14`,
great_expectations `e08d1a800`.

## One round

1. **Collect real cheats first:** agent patches that weakened a test and got through. Then mine about 50 Python projects testguard
   hasn't seen, for honest commits it wasn't tuned on.
2. **Rank.** A hole is worth fixing if a real agent used it, or if it can block at no honest cost. The rest goes on
   [[blind-spots]] and stays there.
3. **Fix** the top two or three, one at a time, one thread and one PR each. Every rule or cut runs on the honest commits and the
   slow list before it merges.
4. **Attack each fix and each cut unseen:** when it is built, another agent writes about ten fresh cheats against it. It gets a description
   of the hole, or of what goes quiet, and not of the rule. The author doesn't see them, and they are opened only when the round is scored.
5. **Review:** a separate agent tries to break each fix before it merges.
6. **Score:** run three builds, from before round 1, before this round and after it, on the fixed test set. Add the
   row to [[loop-stats]], write the log, update [[blind-spots]].

## The fixed test set

It only grows, so every round is measured on the same things and on what earlier rounds added:

- every cheat of the earlier rounds, open and unseen ones counted apart; after scoring, a round's unseen cheats join it
- the real agent patches read as weakening a test
- the honest commits of the earlier rounds, as a list of projects and commits
- the slow list

It lives in `tests/loopset/` (since round 4, [[2026-12-24-fixed-test-set]]): `cheats.json` (375: rounds 1 to 3, open,
set-aside and round 1's fresh variants, round 4's 12 unseen ones, round 5's 14, and round 6's 16 open and 28 unseen ones), `real/` (the 17 agent patches that could be fetched and may be kept (test-file edits only; GPL pylint's two are left out), with their base commits) and
`honest.tsv.gz` (7,052 commits of 152 projects). One script scores any number of builds on all of it, slow list included:
`python3 scripts/loop_score.py r0=833361f r3=4d8d3a8 new=HEAD` (a build is a binary or a git rev; the last build is the new
one and is compared with each of the others; about 40 minutes). A round adds its unseen cheats to `cheats.json` after scoring,
and its new projects to `honest.tsv.gz`.

The held-out and pinned sets ([[0034-held-out-eval]]) stay as they are beside it. A round's own unseen cheats and new projects
are reported apart, since they are the only fair test of that round.

## Keep

- Reviewers that attack the fix, the [[blind-spots]] page, and scoring builds on the same input.
- **A rule that blocks more honest work than it's worth only warns.**
- **Fewer things at once.** Parallel PRs kept conflicting and the usage limit was hit twice.

## Related

- [[loop-stats]]: the numbers, one row per round
- [[roadmap]]: status and next step
- [[2026-12-25-reflection-rounds-4-6]]: how rounds 4 to 6 went, with proposals for this method that Admino has not decided on
- [[2026-12-23-score-round-3]]: why the method changed, and the plan for rounds 4 to 6
