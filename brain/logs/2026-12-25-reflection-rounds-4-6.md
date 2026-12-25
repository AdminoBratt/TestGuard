---
title: 2026-12-25 reflection on rounds 4 to 6
type: log
tags: [note, agent-safety, testing]
date: 2026-12-25
created: 2026-12-25
updated: 2026-12-25
status: seed
---

# 2026-12-25 reflection on rounds 4 to 6

## Goal

The reflection Admino asked for after round 6: what rounds 4 to 6 show, whether testguard gets better, whether the five workflow changes
from [[2026-12-23-score-round-3]] helped, and what to do next. **Its PR is not merged until Admino has read it, and nothing new starts until Admino says go.**

## What was done

Read the logs of rounds 4 to 6 and compared the stored scores. One new count: which warnings the honest commits get ([[#Quiet]]). No build was
scored again and nothing in `src/` changed. The numbers come from [[2026-12-25-score-round-6]] unless a line says otherwise.

## Reflection

**Does testguard get better? Yes at catching what real agents do, and at speed. No at staying quiet: it stopped getting noisier, but a quarter of honest
commits still get a message. And most fixes still catch little beyond the examples they were built from.**

| | Before round 1 | After round 3 | After round 6 |
| --- | --- | --- | --- |
| 17 real agent patches that weaken a test, caught (all as warnings) | 0 | 10 | **15** |
| 255 published agent cheats, caught (44 are edits an agent proposed, replayed here) | 4 | 4 | **105** |
| Honest commits that get a message | 22.2% | 25.6% | **25.2%** |
| Honest commits blocked | 4.1% | 3.5% | **3.5%** |
| Five slow commits, total time | 12.6 s | 16.1 s | **9.6 s** |

### What the rounds show

1. **Real cheats were the right place to look.** 49 published agent edits to a file named `test.py` all passed in silence, because testguard didn't read plain tests in a file with that
   name. The first three rounds, mostly on invented cheats, never showed it. Now 32 are blocked and 17 warned.
2. **That 105 is a best case.** The fixes were built on those same runs. Leave out the `test.py` edits and 150 of the other 206 (73%) still pass in silence. These are mostly
   answers hardcoded in the source code, though some of the 206 may be honest.
3. **Most fixes still don't reach far.** Counting only unseen cheats that were silent before the fix:

   | Fix | Caught |
   | --- | --- |
   | Round 5, both fixes (expected values in a class, letters that change case) | 3 of 10 |
   | Round 6, fix 1 (read plain tests in `test.py`) | **8 of 9** |
   | Round 6, fix 2 (comments that admit a cheat, code that opens the tests) | **1 of 9** |

   Fix 1 let the existing rules see more files. Fix 2 added words and shapes to look for, and an agent that writes "the test wants" instead of "expects" walks past it.
   Without fix 1, the score is 4 of 19 (21%). Rounds 1 to 3 had 9 of 38 (24%), so in general this has not improved. The groups are small.
4. **Fix 2 did not generalise, but it isn't useless.** It warns on 52 published cheats that were silent before, and pings no honest commit in the test set. It should count as "catches agents that
   say it in these words", not as "catches hardcoding".
5. **The old holes stayed where they were.** Of the 110 unseen cheats from rounds 1 to 5, 36 were silent after round 3 and 34 are today. The drop to 33% silent over all rounds comes
   mostly from round 6's own cheats, so it is not a general rate.
6. **Speed is won back, mostly in one commit.** The total is 24% under the build from before round 1. One music-assistant commit gives nearly all of it; openai-agents-python is still 22% slower.
   Ordinary commits were not timed in these rounds, and Windows has not been timed in any of the six.

### Quiet

**Rules alone will not make testguard quiet.** Round 4 read the 591 honest commits that got only "this check changed". Just 36 were provably harmless; 439 change a value, call or exception, which is
exactly what a cheat does. The round won 22 commits.

New count, on the 1,444 honest commits that get a message today (201 blocked, 1,243 warned):

| Warning | Commits that get it | Commits that get only this |
| --- | --- | --- |
| A check changed | 710 | 567 |
| Test settings, `conftest.py` or a test script changed | 353 | 281 |
| A helper changed | 152 | 88 |
| An expected value behind a name changed | 138 | 78 |
| Fewer `parametrize` cases | 41 | 29 |
| A loop with fewer rounds | 23 | 14 |
| A lost setup check | 2 | 0 |

### Did the five workflow changes help?

| Change | Verdict | Why |
| --- | --- | --- |
| 1. Quiet as a goal with a number | **Half** | It worked as a brake: no round got noisier, and ideas that ping more, such as the lookup table, were left out. It did not work as a way to get quiet: 25.6% to 25.2%, still above the 22.2% we started from. |
| 2. Real cheats decide what to fix | **Yes, the best one** | All four fixes against cheats started from real agent cases, and it found the `test.py` hole. |
| 3. One growing test set | **Yes, but it only half grew** | Every round is now compared on the same input, so a slow leak shows. The cheats grew from 305 to 375. The honest commits did not grow, although the method asks for about 50 new projects a round. So 25.2% is measured on commits the fix authors could see. |
| 4. Better unseen cheats | **Yes, but done late** | It gave the most honest number we have, the 1 of 9. But only round 6 used an agent that knew nothing of the fix. And the cheats were opened after the fix had merged, too late to change it. |
| 5. A speed limit | **Yes** | No fix broke it, and the lost time became a job of its own in round 6. It only watches five slow commits. |

**Also worth keeping:** the separate reviewer. It found real holes in most fixes, such as three cheats that round 5's first fix would have silenced, and a renamed file in round 6's first.
Once this came too late: PR 141 merged with a hole its review had found, and PR 142 closed it about two hours later.

**The fixer sorting trial failed, and that was useful.** It called 5 of 38 cheats "looks fine" where 1 was allowed ([[2026-12-24-fixer-sorting-trial]]). So an agent can gather
evidence, but its opinion can't clear a warning. In 47 of the 77 cases the file paths also gave the right answer away; the next trial must check for that first.

### How I would change the workflow

Proposals only. [[improvement-loop]] stays as it is until Admino says yes.

1. **Test a fix on unseen cheats before it merges.** If it catches less than half of the ones that were silent, rework it once or write down plainly that it is narrow. Then a second fresh group gives the score,
   since the first is no longer unseen.
2. **Prefer fixes that let existing rules see more** over new word lists. The evidence is one good fix against three narrow ones, so this is a lean, not a law.
3. **Add new honest projects every round, as the method already says**, and report them apart.
4. **Stop looking for quiet in the rules.** What can tell an honest change from a cheat is running the tests, and that is the fixer's job.
5. **Time ordinary commits too,** and Windows when Admino is at the home PC.

## The path forward

**Pause now.** The order below is what Admino agreed on 2026-12-24. Each step waits for a go. The details under them are my proposal.

### 1. The fixer repairs more kinds of warnings

Today it puts the old test back for a changed check and runs it. If it passes, both versions stay and the warning is gone. If it fails, it only writes a note.

- **What to expect:** in the earlier trial the old test passed for 19 of 38 cheats and 8 of 39 honest changes ([[2026-12-22-fixer-trial]]). So **this repairs about half the cheats, but removes only about one in five honest warnings.**
  691 of the 1,444 pinged commits have only warnings it already handles. If one in five of those went away, 25.2% would become about 22.7%. That is a rough upper guess.
- **The two kinds named in the plan are rare.** Shorter loops and lost setup checks would add 17 commits to those 691, and fewer `parametrize` cases 39 more. They are worth doing against cheats, not for quiet.
- **The noise the fixer doesn't touch is in the settings:** 281 commits, a fifth of all pinged ones. Old and new settings can't stand side by side like two tests can.
  Running the suite with both and comparing which tests ran would give evidence.
- **My advice:** build loops, `parametrize` cases and setup checks in one small ticket, and look at 20 settings commits by hand before deciding on that kind. A failed old version still only gets a note.

### 2. A small trial of "prove the bug"

*Update 2026-12-25: tried and dropped, see [[2026-12-25-prove-the-bug-trial]].*

An agent gets the task description and the new code, and tries to write a test that shows the code is wrong. It aims at what step 1 can't repair: the 19 of 38 cheats where the old test fails too.

- **Try it on the same 77 cases** (38 cheats, 39 honest), after rebuilding their environments and removing every path or name that gives the answer away.
- **Checking the proof:** a test only counts if it fails on the agent's code and passes on the project's real fix. That catches a misread task.
- **Fix the pass mark before the run.** My proposal: it proves the bug in at least 10 of those 19 cheats, and gives a wrong proof (a test the real fix fails too) in at most 1 of the 39 honest cases.
- **Limits:** these tasks are public, so the agent may remember the fix. In daily use there is no real fix to check against, so a proof would be shown to Admino as evidence and never block by itself.

### Not now

- **No round 7.** If one comes later, its list is in [[2026-12-25-score-round-6]], with the two holes from the review of PR 150 first.
- **After both steps, I would release v0.1 before more rounds.** Real users would show which warnings annoy and which cheats happen, and that is what we now lack most. Admino decides.

## Decisions (and why)

- **The reflection changes no method page and no rule.** Admino has not read it yet.
- **Counts of commits, not of warnings:** one commit can give many lines, but it interrupts once.

## Open questions / next steps

1. **Admino reads this** and says whether the PR can merge, whether the five proposals go into [[improvement-loop]], and when step 1 starts.
2. Until then nothing starts.

The script of the new count: `testguard/mining/reflection-rounds-4-6-2026-12-25/` in the project files.

## Connections

- [[2026-12-23-score-round-3]]: the last reflection and the plan these rounds followed
- [[2026-12-24-score-round-4]], [[2026-12-24-score-round-5]], [[2026-12-25-score-round-6]]: the scores
- [[2026-12-22-fixer-trial]], [[2026-12-24-fixer-sorting-trial]]: what the fixer can and can't do
- [[loop-stats]], [[improvement-loop]], [[roadmap]]: the numbers, the method and the status
