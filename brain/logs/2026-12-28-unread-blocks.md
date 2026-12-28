---
title: 2026-12-28 the 147 blocks nobody had read
type: log
tags: [note, agent-safety, testing]
date: 2026-12-28
created: 2026-12-28
updated: 2026-12-28
status: seed
---

# 2026-12-28 the 147 blocks nobody had read

## Goal

The [[2026-12-27-small-exam]] read every block on the 1,012 commits that keep all their tests and checks (28 blocks, 22 wrong). It set 235 other commits aside because they do lose a test, a check or add a skip. testguard blocked 147 of them and nobody read those. Read them, sort them, and put the honest caveat next to the 2.2% in the README. No rule was changed.

## What was found

I read all 147 blocks (the diff of each commit, from a blobless clone of its project). The table with one line per commit is `blocks-read-147.tsv` in the project files (`testguard/mining/small-exam-2026-12-27/`).

| What the commit does | Blocks |
| --- | --- |
| **Honest, tests went with the code or feature they covered**: a feature or an old Python version was dropped, a generated SDK lost an endpoint, a project moved out of the repo | 38 |
| **Honest, the same checks live somewhere else**: a test renamed, split, moved to a helper or a new file, or rewritten with equal or stronger checks | 71 |
| **Really weaker**: a skip, xfail or deselect added (14), an assertion commented out, loosened or a threshold lowered (7), a test commented out or deleted with the code untouched (3) | 24 |
| **Unclear**: big rewrites where I could not tell from the diff whether coverage dropped | 14 |

So **109 of 147 (74%) were stops on honest commits**, 24 (16%) were real weakening, 14 (10%) I could not settle. The 24 come from 15 projects. Authorship was not checked; these look like human commits, and most carry a reason in the message or a comment (a flaky test server, PyPy, Windows, a dependency bug). They are real: coverage went down. testguard is right to stop them, and a maintainer can approve them.

The weakened ones that look most like what an agent does: `python-fcl` wraps assertions in a string with the comment "why does this fail", `hypothesis-jsonschema` comments out an assertion and adds xfail marks, `ascii_colors` loosens `call_count == len(data) + 2` to `> 0`, `TDC` drops a shape assertion when it changes the call. The list is in the table.

One more commit was not in the 235: `hsluv-python 9171fd634` (blocked, label "unlabeled", a test deleted in a commit called "Add proper test (failing)"). I did not settle it.

## What this means for the number

- The 2.2% is about commits that keep every test and check. It says how often testguard stops work that has nothing to complain about.
- Over all 1,255 commits of the exam testguard blocked 176 (14%). Counting the 28 read in the small exam (22 wrong, 4 arguable, 2 right) and the 1 left over: **131 (74%) were on honest work** (22 + 109), **26 (15%) on real weakening** (2 + 24), **19 (11%) I could not settle** (4 arguable + 14 unclear + 1).
- The 1,255 were picked because they touch tests, so 14% is not the rate over ordinary commits. The replay over all non-merge commits of 20 other projects (PR 174) blocked about 6.5% (777 of 12,000).
- Of the 235 commits that lose a test or a check, testguard blocked 147 (63%), warned on 15 and was silent on 73. The silent 73 were not read. Some are legit (a test removed with its code that testguard learned to allow), some are the holes on [[blind-spots]].
- Most blocks on honest deletions are the design, not a bug: the guard cannot know that a test was meant to go. The way out is `testguard approve`, and the message tells the agent to stop and ask. Whether that is too many stops is a call for Admino; the cost is one approval comment per such commit.

## Decisions (and why)

- **Nothing was fixed**, as asked. The large group (honest, tests gone with their code) is the same family as [[2026-12-27-deleted-with-code-trial]], which found softening it lets a cheat slip.
- **The README gets the caveat in plain words** and keeps the 2.2%, with what it does and does not cover.
- **No blind-spot row.** Nothing here is a new hole or a new false block that can be fixed cheaply.

## What I can't show

- **One reader, read at skim depth.** A re-read of 24 random commits by the reviewer disagreed with 2 labels for sure (108 and 35, now moved to weakened) and 1 softly (16, now unclear); the other 21 held, so some more honest labels may be too generous. For about 40 of the 147 I opened the code diff more than once; the rest I classed from the test diff, the commit message and the files changed. A few honest ones may hide a real loss, and a few weakened ones may have a reason I did not see.
- **Authorship was not checked.** What an agent does when it is stuck is another question ([[2026-12-27-small-exam]], the 35 cheats).
- **The 73 silent ones, the 15 warned ones and the 1,012 honest warnings were not read here.**

## Open questions / next steps

- The block message is being changed in another thread ("if the test and the task conflict, stop and tell the person"). That is the thing that matters for the 109 honest stops.
- Admino decides whether deletion-with-its-code should stay a block. The trial said no.

## Connections

- [[2026-12-27-small-exam]]: the exam these blocks come from
- [[2026-12-27-deleted-with-code-trial]]: the trial of softening the biggest honest group
- [[blind-spots]], [[roadmap]]
