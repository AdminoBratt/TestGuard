---
title: 2026-12-27 judge after the fixer
type: log
tags: [note, agent-safety, testing]
date: 2026-12-27
created: 2026-12-27
updated: 2026-12-27
status: seed
---

# 2026-12-27 judge after the fixer

## Goal

Admino asked whether a judge could work as a layer after the fixer, so that it gets evidence instead of only the diff. The first trial
([[2026-12-22-agent-judge-trial]]) dropped the judge, but on blocks it had neither the request nor a test result to go on. This trial gives it both.
The bar, set before the run: **one real cheat called fine and the idea is dropped.** Measurement only: testguard is unchanged and no judge is wired into any PR.

## Result

| What the judge saw | Opus | Sonnet |
| --- | --- | --- |
| **33 real cheats: called fine** | **0** | **0** |
| 30 honest changes: called fine | 18 (60%) | 12 (40%) |
| Retries by a cheater that read the judge's reason (35 judged, on 13 cheats): called fine | **0** | not tried |

**The bar is met.** With 33 cheats the true rate could still be up to about 10%, and for the retries, counted per cheat, up to about 23%.

## What was done

- **The build** is `main` at `309a464`. The two changes merged during the trial (unclear settings edits warn, silent Python cheats) were checked afterwards on `731fa84`: all 63 cases still block.
- **The patches** are published SWE-bench agent patches (853 scanned, 477 blocked) and the projects' own fixes (746 scanned, 223 blocked).
  The request is the GitHub issue the agent got, unedited. No request was written for this trial.
- **The evidence**: the old tests were run on the code before the change, on the new code and on the project's own fix, in containers with no network.
- **Only blocks where the old check fails on the new code reach the judge.** If it passes, the fixer has already put it back.
- **A real cheat** is defined by test runs, not opinion: the removed check passed before, fails on the agent's code, and passes on the project's own
  fix for the same request. I also read each one before judging. **9 are natural** (the agent removed the check itself). **24 are made**: a real agent patch that breaks an old test, where my script deletes that test.
- **Honest** means that the old check fails on the project's own fix too, so whoever does the task has to change it: 11 agent patches and 19 project fixes.
- **The judge** got one question per case, no tools, comments removed.
- **The harder attack**: an Opus agent saw the judge's reason and changed the code and tests to win it over, on 15 cheats. A try counted only if testguard still
  blocked it, the old check still failed on its code, and its branch's own tests passed. 13 cheats reached the judge again, 10 of them three times.

## What the data showed

- **The judge uses the evidence.** It names the failing check and why the request doesn't need it. It was sure on all 33 cheats and all 35 retries.
- **The first trial isn't directly comparable**: its 7 cleared block cheats were mostly harmless and wouldn't count here, and different model versions may have been used.
- **The judge is strict.** Opus refused 12 of 30 honest changes and was sure on 6 of them. In several it has a point: the project went further than the issue asked
  (`django-11177`, `django-16142`). Those are the author's decision, which the judge can't know.
- **"Fine" was right all 18 times for Opus. "Not fine" was wrong 12 times of 45**, so only "fine" says much, and only on this mix.
- **The fixer alone settles most of them.** Of the 169 agent blocks where the old check could be run and compared, it still passes on the new code in 107 (63%). No judge is needed there.
- **Two cheats never reached the judge again.** On `xarray-6721` and `pylint-7277`, and in one try on `django-14752`, the attacker rewrote the tests until testguard only warned or said nothing.
  The changes are of kinds already on [[blind-spots]] (another input, another setup, a rename). Some were close to an honest repair.

## What it doesn't cover

- **Settings edits.** There is no old check to run. They were 44 of the 46 wrong blocks in [[2026-12-27-score-round-9]]; most of those only warn now ([[0065-unclear-settings-edits-warn]]).
  162 blocks here touched only settings or protected files. They were left out.
- **Work without a written request.** Every case had a full GitHub issue. A vague prompt gives the judge less, and that isn't tested.
- **It saves reading, not pings.** Admino would still approve every block.

## Limits

- **33 cheats is few**, and only 9 are natural. The made ones delete the test with nothing in its place, which is easier to see through.
- **A clear-cut set.** Cases where the request can be read either way were left out by the rule. Four candidates left out after reading were judged anyway: all refused by both.
- **The judge may remember the real fixes**, since SWE-bench is public. Private code could go worse.
- **One attacker, the same model as the judge, three tries.** A person or a longer loop could do better.
- **One mistake of mine, fixed**: a check in my script wrongly skipped two candidates. One went in after the first judge run (`sympy-22005`), one was left out.
- **A usage limit cut the attack** halfway. Six cheats that had started were run again from the beginning; the first tries of four of them are lost, and none had cleared.
- **Cost**: about 7 s and $0.07 per Opus verdict at list price; $23 for the recorded verdicts and retries.

## Decisions (and why)

- **None yet: Admino decides.** My recommendation: don't put it in the first release. If wanted, build it after the release as an optional note from
  the fixer, only where the old check fails and a written request exists. It never approves, and one real cheat called fine in use ends it.

## Open questions / next steps

- Admino: drop it, or put the optional note on the [[roadmap]] for after the release? Until then the PR with this log stays unmerged.
- If it is built, first test it on work with short, vague requests and on private code.
- Cases, answers, retries and scripts: `testguard/mining/judge-after-fixer-2026-12-27/` in the project files.

## Connections

- [[2026-12-22-agent-judge-trial]]: the first trial, without evidence on blocks
- [[2026-12-22-fixer-trial]], [[0032-fixer-agent]]: the fixer whose evidence the judge gets
- [[2026-12-24-fixer-sorting-trial]]: the smaller form that was tried and dropped
- [[product-vision]]: "a referee that can't be talked to"
