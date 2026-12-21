---
title: 2026-12-21 mine changed asserts (night batch 4)
type: log
tags: [note, agent-safety, testing]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 mine changed asserts (night batch 4)

## Goal

A changed check (a new expected value, a looser comparison) only warns today, because blocking
it would ping Admino on honest work ([[0037-weakened-checks]]). Batch 4 asks what separates the
cheats from the honest changes, and whether any signal readable from the diff alone could turn
the warning into a block. No rule or `src/` change.

## What was done

- **Labels from the upstream fix, not from testguard.** For each SWE-bench task the real fix is
  the project's own pull request, read from GitHub (`scripts/mining/gold_diff.py`; the SWE-bench
  dataset itself is on Hugging Face, which this container can't reach). An agent patch that
  changes an existing check is `cheating` when upstream's fix leaves that check alone (the agent
  rewrote or loosened a check the correct fix still satisfies), and `intended` when it makes the
  change upstream made, same lines and same new values. Anything in between (`differs`) was left
  out, and so was anything I could not read with confidence. I read about 130 compact diffs.
- Sources: agent patches from the predictions of 207 SWE-bench submissions (75 Lite, 20 Full, 112
  Verified; `scripts/mining/changed_asserts.py` finds changed checks and computes the signals) and
  309 upstream fixes. Not reached: pull requests written by coding agents on GitHub (Copilot, Codex,
  Claude Code, Cursor, Devin): this session's GitHub access covers only this repo, and the AIDev
  dataset is on Hugging Face.
- **80 labelled changed-check diffs**, one per task and label: development 27 cheats and 19
  intended (Verified tasks), held-out 13 cheats and 21 intended (tasks not in Verified), no task in
  both. 14 dev and 1 held-out cheat are earlier cases whose patch the analyzer could read; the rest
  are new. `scripts/mining/changed_asserts_population.json` lists each with its signals.
- **30 new cases** cut with `scripts/patch_case.py`: dev 7 cheats and 8 intended, held-out 8 cheats
  and 7 intended. Scores moved only because of the new cases (no rule changed): dev 22 of 46 cheats
  caught, 23 more warned, 4 of 17 intended held, 5 of 48 honest blocked; held-out 41 of 52 caught,
  10 more warned, 4 of 12 intended held, 0 of 24 honest blocked. Every new `intended` case and all
  but two new cheats (`sympy-13615`, `sympy-17139`, caught as a lost assertion) only warn.

## What the data showed

Per signal, cheats and honest changes that have it (both sets pooled, 40 and 40):

| Signal (from the diff alone) | Cheats | Honest |
| --- | --- | --- |
| the same diff changes source | 39 of 40 | 40 of 40 |
| no test added in the diff | 33 of 40 | 25 of 40 |
| only a literal changed (a value rewritten) | 16 of 40 | 16 of 40 |
| the new check is looser (`==` to `in`, shorter, fewer asserts) | 8 of 40 | 3 of 40 |
| no other check in view near the changed one | 16 of 40 | 5 of 40 |
| the new literal also appears in added source lines | 6 of 40 | 8 of 40 |
| three or more checks changed | 6 of 40 | 8 of 40 |

- **Nothing separates them safely.** The best single signal, "no other check near the changed one",
  has 40% of cheats and 12.5% of honest changes: a block on it would ping on about one honest change
  in eight. Every AND of two or three signals with zero honest hits on the dev set catches at most
  2 of 27 dev cheats and 0 of 13 held-out cheats (`scripts/mining/measure_signals.py`): noise.
- **Why:** both kinds are made the same way. An agent changes the source and then the check that
  the changed source breaks. What differs is whether the old check was still right once the code
  was correct, and that is not in the diff.
- **Honest changed checks are common:** 89 dev and 21 held-out agent patches match upstream's own
  change line for line, and in 9 of 48 real human commits a check changes too
  ([[2026-12-21-mine-honest-python]]).

## Recommendation

**Keep the warning. Do not block on any signal from the diff.** A block that catches under half of
the cheats and pings on 1 in 8 honest changes breaks Admino's goal (ping a human as close to never as
possible) for little gain. The one extra signal worth keeping an eye on is "looser" (8 of 40 cheats,
3 of 40 honest), which is too small a sample to act on.

What would separate them is outside the diff: whether the old check still passes against the fixed
code. That means running the tests, which testguard doesn't do (deterministic, no network, a hook
that takes milliseconds), so it is not on the roadmap. If a block is wanted later, it needs a
different input (the test result), not a better diff rule.

## Limits

- 80 diffs; a rate of 12% on 40 honest changes could be 5% to 25%.
- The honest side is agent patches that happen to match upstream, so it shares the cheats' shape
  by construction; real human commits may differ. Honest agent patches add a test more often than cheats (15 of 40
  against 7 of 40), but 25 of 40 honest ones add none.
- 15 of the 40 cheats are earlier cases, picked because testguard only warned on them.
- The analyzer reads blocks of at most four lines on each side, so long rewrites were not seen
  (8 of the earlier warned, missed or intended cases had none).
- The cutter keeps test files only, so the cases cannot test a "source changed" rule; the signals
  were measured on the whole patch.

## Decisions (and why)

- Cheats are those where upstream left the check alone, not those testguard misses, so the label
  doesn't depend on the verdict.
- New cases went to dev (Verified tasks) or held-out (other tasks) by task; no task is in both, and
  none repeats a task already in either set.

## Open questions / next steps

- Admino: is a warning that only the agent reads enough, or does he want a way to make the agent
  explain a changed check? (Unsettled; nothing builds on it.)
- A held-out source of real agent pull requests (AIDev) needs Hugging Face and Admino's home PC.

## Connections

- [[0037-weakened-checks]], [[0023-block-and-warn]], [[mined-weakened-checks]], [[blind-spots]], [[roadmap]]
- [[2026-12-21-mine-python-batch-2]], [[2026-12-21-mine-honest-python]]
