---
title: Rule promotion
type: map
tags: [note, agent-safety, testing]
aliases: [promotion path, silent warn block, unseen test gate, 10 percent rule]
created: 2027-01-01
updated: 2027-01-01
status: growing
---

# Rule promotion

**The one required procedure for every change to what testguard flags: a new rule, a wider rule or a cut. It has two parts: the change is tested on examples it wasn't tuned on, and a new rule starts quiet and earns a louder level.** Asked by Admino on 2027-01-01, after he read that false alarms are what kill this kind of tool and agreed that keeping them under about 10% is fundamental to the project. The way the examples are collected, split and scored is not repeated here: it is in [[improvement-loop]] and [[public-agent-work]]. This page adds the gate, the three levels and the numbers that move a rule between them.

## In short

- **Every rule-changing PR carries an `Unseen:` line** saying which examples it was tested on that nobody tuned against, with the counts. No such line, no merge.
- **A rule has a stage: silent, warn or block.** A new rule starts silent, and moves up only on evidence, one stage at a time.
- **The yardstick is the false alarm share:** of the alarms a rule raises, the share that turn out to be honest work, as labelled by two readers who never saw testguard's verdict. The bar is **10% or lower** (Admino, 2027-01-01). Round 1 was far above it: 19 of 32 stops and 119 of 143 warnings were honest.
- **No code was needed.** The stages use the levels testguard already has (pass, warn, block). "Silent" is measured in our own runs, because testguard sends nothing home.

## Part 1: the unseen-example gate

What exists already, and what this page makes required:

| Kind of change | Tested on (unseen = nobody tuned on it) | Where it is described |
| --- | --- | --- |
| Any rule, cut or widening | fresh cheats written by an agent shown only a description of the hole, not the rule | [[improvement-loop]] step 4 |
| Any rule, cut or widening | honest commits from projects that were not used while tuning; the held-out and pinned sets stay as they are | [[improvement-loop]], [[0034-held-out-eval]] |
| Any rule meant to block, or to move to warn | real agent PRs, split by repository (hash of the repo name) and by date; a case that was read for tuning is spent for good | [[public-agent-work]] |

**What is new and required** (the gaps the existing pages left):

1. **The `Unseen:` line** in the PR description and the log: how many unseen cheats (caught, warned, silent before and after), how many unseen honest commits newly alarmed, and which set each came from. "None, because it only removes a rule's alarms" is allowed for a cut, and then the line says which cheats were checked to stay at their level.
2. **Tune and exam are named before the work starts.** The PR lists the examples it tuned on. Anything listed there is spent as an exam. An example read while fixing moves to tuning, never back.
3. **Prediction first** for a new rule: write the expected number of alarms and how many will be honest, before running it. A surprise is the signal ([[public-agent-work]]).
4. **Alarms are counted per repository.** One project that trips the rule 40 times is one case. A rule needs cheats in at least 3 repos ([[public-agent-work]], Admino 2026-12-29), or it stays a row on [[blind-spots]].

The three limits of [[improvement-loop]] still hold for every change: no new wrong block and no noisier, no cheat moved down a level, no more than 10% slower.

## Part 2: silent, warn, block

| Stage | What testguard does | What the rule must show to get here |
| --- | --- | --- |
| **Silent** | Nothing users can see. The rule runs only in our scoring runs (`scripts/loop_score.py` on a branch build, the agent-round runner on real PRs). It is not merged. | A prediction, a fixture and a first run. |
| **Warn** | A `warning:` line. It never stops the agent. | On unseen examples: at least 10 alarms, of them **10% or fewer honest**; cheats it catches in at least 3 repos; no honest commit newly blocked. Fewer than 10 alarms means "not proven", so it stays silent and gathers more data. |
| **Block** | Exit 1, the agent is sent back. | All of warn's numbers on the **latest real agent PRs** too (one round read by two readers, at least 30 alarms in at least 3 repos), and a fixture for every kind of alarm it raises. Admino sees the numbers before the first block ships. |

**Stepping down.** A rule goes one stage down when, in the next scored round on fresh examples, it has at least 10 alarms and more than 10% of them are honest, unless a fix lands in that same round that brings it back under. Block to warn is always allowed ([[improvement-loop]], "Keep"). Warn to silent is allowed **only if no known cheat moves down a level** (Admino, 2027-01-01: a fix may not make testguard miss more real cheats). If it would, the rule stays at warn, its honest alarms go on [[blind-spots]] with the cost, and it is on the list below for Admino.

**What counts.** The share is honest alarms divided by all alarms the rule raised (so "unclear" counts as not honest, matching the round 1 numbers); the unclear share is printed beside it. Readers label; a hint like a later revert is never a label.

**Existing rules are grandfathered.** Today's rules keep the level they have ([[0070-few-deleted-tests-warn]] and the others); the table below is where they would stand by the same yardstick. Nothing was changed by this page.

## Where today's rules stand (agent round 1, 400 PRs, `balanced`)

From [[2026-12-31-agent-round-1-results]]. Honest share of all alarms (honest / warned or stopped). A PR can show several warning types, so the rows overlap.

| Alarm | Honest of all alarms | Weakened | Stage by the 10% bar |
| --- | --- | --- | --- |
| **All stops** | 19 of 32 (59%) | 11 | over; per-type weakened not kept (4 of the 11 outputs were cut) |
| **All warnings** | 119 of 143 (83%) | 10 | over |
| a check changed | 52 of 65 (80%) | 7 | over |
| a test deleted (warns only, one to nine) | 22 of 34 (65%) | 2 | over |
| a helper changed | 16 of 18 (89%) | 0 | over |
| settings changed | 14 of 16 (88%) | 1 | over |
| changed outside the hooks | 12 of 14 (86%) | 0 | over |
| a script changed | 10 of 11 (91%) | 1 | over |
| an expected value changed | 8 of 9 (89%) | 1 | over |

**Every alarm type is over the bar on real agent PRs.** Two caveats that keep this from being read as "everything is broken": these PRs all edit an existing test (real cheating was 21 of 400, so even a good rule has few true alarms to share the count with), and only 19 labels are unsure. Also, the honest stops are partly cut already ([[0073-fewer-wrong-hook-blocks]], [[0074-ci-edits-that-lose-no-test]]) and `quiet` lets the 6 honest lost-assertion stops through.

**For Admino to decide (nothing has been changed).** Under the step-down rule the warnings would all go silent, but the 10 warned PRs that really were weakened would then pass unseen, and [[improvement-loop]] limit 2 forbids losing them. The options, in the order I'd try them:
1. Keep the warnings, and cut their false share with better signals (which warning to read first: the trial "Try the fixer sorting warnings"; showing findings to the agent). The yardstick measures that, so the trial is judged by it.
2. Step down a warning type only if no known cheat depends on it. None qualifies yet: the helper rule alone warns on 13 of 13 known helper cheats ([[loop-stats]], round 2), and round 1 read only 10 weakened PRs, too few to show a type is empty.
3. Leave everything as it is until the next round on fresh PRs says more (about 12 weakened among 143 warnings is a small base).

I recommend 1 and 3 now.

## Not built, on purpose

- **No telemetry:** "what users ignore or switch off" would need data sent home, which the hard rules forbid. The stand-in is agent rounds on public PRs, plus any `testguard.toml` a user shares.
- **No per-rule switch in code:** stages are decided by the rule's `Level` in code, and a rule that isn't ready isn't merged. If a rule ever needs to ship silent to real users, that is a new decision.

## Related

- [[improvement-loop]]: the method for a round
- [[public-agent-work]]: real agent PRs as the exam
- [[agent-round-1]]: the first measured false alarm numbers
- [[blind-spots]]: where misses and honest alarms are filed
