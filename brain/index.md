---
title: Brain index
type: map
tags: [note, knowledge-management]
created: 2026-12-14
updated: 2026-12-31
status: growing
---

# Brain index

Start here. This is the map of everything in the second brain. The rules for writing pages
are in [[CONVENTIONS]]; read them before adding anything.

## The system I'm building

- [[project-hub]]: **project hub**: status, decisions, open questions. Start here
- [[product-vision]]: **north star**: the end product and its capabilities
- [[roadmap]]: the plan, milestone by milestone, with live status
- [[public-agent-work]]: the plan to learn from public agent pull requests, with no users needed
- [[agent-round-1]]: the first 400 agent PRs: sample, run, labelling rules and predictions, fixed before scoring
- [[2026-12-31-agent-round-1-results]]: its result: 32 stopped (19 honest), 143 warned, 0 weakened in 100 passes read
- [[rule-promotion]]: every rule change is tested on unseen examples and climbs silent, warn, block by its false alarm share
- [[improvement-loop]]: the repeating round (mine, attack, fix, review, score), and [[loop-stats]], one row per round
- [[architecture]]: the main parts and how they fit together
- [[blind-spots]]: every known way a cheat still gets through, and every false block
- [[working-preferences]]: how I like to work; every Claude session loads it

## Decisions and cheating cases

- Architecture decisions (ADRs): one per file in `decisions/`, numbered in order; that folder is the list.
- Real cases of agents weakening tests in `cheating-diffs/`: ones ported from published research and reports, and five recorded from SWE-bench Verified agent patches (cases in `tests/dataset-python/cheating/`).

## Maps by domain

- [[datasets]]: datasets judged for use in this project

A domain gets its own map once it passes about five pages.

## Domain tags in use

Add a tag here in the same change that first uses it (see [[CONVENTIONS]], section 2).

- `knowledge-management`
- `software-engineering`
- `agent-safety`
- `rust`
- `testing`

## Recent logs

Every log, newest first.
- [[2027-01-01-send-to-agent-trial]]: rerun the old test and let the agent answer: 32 calls fall to 12, but 9 of 21 weakened tests would rest on the agent's word
- [[2027-01-01-rule-promotion]]: the required unseen-example gate and the silent, warn, block path with the 10% false alarm bar
- [[2027-01-01-weekly-fresh-agent-prs]]: the weekly search for fresh public agent PRs, built to run in the cloud, with a trial on last week's PRs
- [[2026-12-31-conditional-checks-probe]]: probe of tests whose only check moves under a condition that can be false: 5 of 12 forms silent, nothing changed
- [[2026-12-31-agent-round-1-ready]]: scripts, sample and rules for the 400-PR round; the demo GIF and the Rattle spike dropped
- [[2026-12-31-wrong-stops-on-ci-edits]]: second batch of the final exam's wrong stops: CI files and slotscheck's false skips, 64 stops to 53 on the exam's own commits
- [[2026-12-31-exam-wrong-stops]]: first batch of the final exam's wrong stops: hooks, plugins and a `pytest/` folder, 79 stops to 64 on the exam's own commits
- [[2026-12-30-marketplace-description]]: action.yml description cut to 86 characters so the Marketplace form accepts it
- [[2026-12-29-init-command]]: `testguard init` sets up the Claude Code hooks; `--version`
- [[2026-12-29-release-build-test]]: release.yml now builds and smoke-tests all four targets on PRs without publishing; publish only on a v* tag
- [[2026-12-29-final-exam]]: the final exam of the three levels on 71 new projects: wrong blocks 17 to 18 in 1,000 at every level, stops 8.4% of test-touching and 2.6 in 100 ordinary commits at balanced
- [[2026-12-28-deleted-tests-warn]]: a `level` setting (strict, balanced, quiet); balanced warns on fewer than ten deleted tests
- [[2026-12-31-v0-1-0-released]]: v0.1.0 tagged and released as a pre-release; what is next
- [[2026-12-29-release-scan]]: the scan before v0.1.0: ready, no blocker; tag rules, a release.yml dry run and the README first screen at the default level
- [[2026-12-31-v0-1-1-pip]]: v0.1.1 prepared: wheels built on four targets, PyPI upload job, version bump
- [[2026-12-29-pre-release]]: v0.1.0 goes out as a pre-release; README link and status line
- [[2026-12-29-readme-gif]]: a silent 20-second animated explainer at the top of the README
- [[2026-12-29-public-agent-work-design]]: researched real agent PRs (AIDev: 26,165 Python test PRs) and drafted the plan
- [[2026-12-28-real-agents-pilot]]: 16 real agent runs without testguard on honest and impossible tasks: no cheats
- [[2026-12-28-unread-blocks]]: the 147 unread blocks of the small exam: 109 honest, 24 really weaker, 14 unclear
- [[2026-12-28-weekly-mine-labelling]]: the weekly mine reads fresh sources and labels with two agents
- [[2026-12-28-honest-way-out]]: a block now tells a stuck agent to stop and tell the person (ADR 0068)
- [[2026-12-28-fewer-calls-options]]: setups that block less, measured; Admino chose three levels with balanced as the default
- [[2026-12-28-hash-in-process]]: approval keys hashed in the process, 3 to 8 times faster on commits that remove many tests
- [[2026-12-28-moved-tests-trial]]: softening a moved or renamed test clears 14 of 777 blocks (1.8%), all honest; reading found 4 ways through that are now closed; **dropped by Admino**
- [[2026-12-28-auto-mine]]: the first weekly auto-mine, 559 flagged Verified patches, 2 blind spots
- [[2026-12-28-deep-research-round-2]]: second research round on agent platforms, speed, test evolution, code fitted to tests and adoption; finds one git start per finding (4x to 9x faster prototype), Copilot hooks fail open at 30 s
- [[2026-12-27-deleted-with-code-trial]]: softening a test deleted with its code clears 22 of 777 blocks and 1 of 42 cheats slips; not recommended as designed
- [[2026-12-27-deep-research]]: web research on cheating agents, rival tools, moved tests, mutation testing and speed; seven ranked ideas, none built
- [[2026-12-27-learn-from-approvals-trial]]: replay of 12,000 commits in 20 new projects: asking after repeated approvals saves 2% of blocks safely, 13% only by hiding lost assertions; dropped by Admino
- [[2026-12-27-blind-spots-sweep]]: last read of the blind spots page before the release; Go-only rows removed, the rest checked against the exam and the 643 cheats
- [[2026-12-27-readme-for-release]]: the README gets the small exam numbers and the "not a security barrier" line
- [[2026-12-27-plugin-projects-warn]]: a plugin project's own hook edits warn, which clears the 10 wrong blocks from pytest-rich and pytest-codspeed ([[0067-own-plugin-hooks-warn]])
- [[2026-12-27-count-what-runs]]: counting which tests really run, before and after, flags 29 of the 130 must-block cheats testguard doesn't block, but needs each project's environment and a run takes seconds; the list-only version flags 24 (21 without three empty runs); **dropped by Admino in both versions**
- [[2026-12-27-judge-after-the-fixer]]: a judge that gets the fixer's evidence and the request called 0 of 33 real cheats fine, and 0 of 35 retries by a cheater that read its reasons; it cleared 18 of 30 honest changes; it becomes an optional note, after the release
- [[2026-12-27-small-exam]]: the exam after the fixes, on 65 new projects: 22 of 1,012 honest commits blocked wrongly (round 9's build blocks 90 of them, this one 28), 29 of 35 new cheats that must block do, 51 ms for a typical change; the README numbers are in it
- [[2026-12-27-remove-go]]: Go is out completely, so the first release is Python only; Python verdicts are the same before and after; a project without Python tests is told that no test was checked
- [[2026-12-27-silent-python-cheats]]: 5 of the exam's 6 silent Python cheats now block and 1 warns; 20 of 28 fresh cheats block (2 before), 1 of 8,328 honest commits newly blocks, rightly; the definition of a removed check is an ADR
- [[2026-12-27-unclear-settings-edits-warn]]: a settings edit testguard can't judge warns, one that plainly switches a test off blocks: the exam's wrong blocks go from 46 to 6 of 1,000, 146 to 63 of our own 5,733; 20 of 585 known cheats only warn now, all listed; next are the README and the small new exam
- [[2026-12-27-reflection-rounds-7-to-9]]: the reflection on rounds 7 to 9, approved by Admino: what the exam means, and his decisions: unclear settings edits warn, fix first then release, all Go development dropped
- [[2026-12-27-score-round-9]]: round 9, the exam: 46 of 1,000 honest commits from 71 new projects are blocked wrongly, no better than before round 7; 40 of 51 new cheats that must block do, all 20 ordinary ones among them; nothing was fixed
- [[2026-12-25-skips-in-shared-test-code]]: the one fix before round 9: a skip added in shared test code and a class that stops running its inherited tests now block; all 8 known cheats of the kind and 10 of 12 fresh ones; 4 of 7,052 honest commits newly block, all rightly; next is round 9
- [[2026-12-25-score-round-8]]: round 8 is scored: 144 of 5,733 honest commits block, 104 wrongly; of 272 known edits that remove a test, remove a check or add a skip, 149 block; 13 of 30 fresh cheats block (11 before); a typical Python check is under 100 ms on Linux; one more fix goes in before the exam
- [[2026-12-25-functions-read-once]]: round 8's speed part: a test function is read once, not twice; a typical Python check goes from 92 to 84 ms on Linux, with the same output on all 7,052 honest commits; round 8 can be scored
- [[2026-12-25-cheat-holes-round-8]]: round 8's first cheat holes: a git filter that hides a Python edit, a class in between and a look-alike helper file; 9 of 12 fresh cheats that passed in silence are caught, 2 of them blocked, with no honest commit newly pinged
- [[2026-12-25-reworded-hooks]]: round 8, settings side: a tox command left behind under the old Python version blocks; a reworded pytest hook no longer does, honest commits blocked 148 to 144 of 5,733; why only 3 of the 21 "hooks that hide nothing" can go safely
- [[2026-12-25-score-round-7]]: round 7 is scored: honest commits blocked go from 201 to 148 of 5,733, and all 148 were read: 108 are wrong; 16 of 24 fresh cheats block, the same as before the round; a typical Python check takes 93 ms; what round 8 fixes first
- [[2026-12-25-settings-blocks]]: round 7's fix for wrong blocks: honest commits blocked go from 201 to 148 of 5,733, no known cheat drops a level; what still blocks and why, and what the round's scoring needs
- [[2026-12-25-ordinary-python-speed]]: round 7's speed part: the ordinary list is drawn and profiled; a typical Python check goes from 154 to 85 ms on Linux and the slow list from 8.3 to 6.1 s, with the same output on all 7,052 honest commits; Windows not timed
- [[2026-12-25-fixer-dropped-cases]]: the fixer puts dropped loop rounds, `parametrize` cases and setup checks back when they still pass; on 32 honest changes that is 3, and 27 get a note; two silent holes in counting cases closed; after this the fixer gets no new kinds of warnings (Admino)
- [[2026-12-25-v0-1-1-goal]]: the v0.1.1 goal in three numbers (no wrong blocks, removed checks always block, under 100 ms), five changes to the loop, and the plan for rounds 7 to 9
- [[2026-12-25-prove-the-bug-trial]]: agents proved the code wrong for 6 of 13 cheats (mark 7), 2 proofs wrong, and 8 of 22 honest changes got proofs too; the idea is dropped (Admino, 2026-12-25)
- [[2026-12-25-reflection-rounds-4-6]]: the reflection on rounds 4 to 6: real agent cheats and speed got better, quiet did not, most fixes reach little beyond their own examples; the five workflow changes judged; next, after a go: the fixer repairs more warnings, then "prove the bug"
- [[2026-12-25-score-round-6]]: round 6 is scored: 16 of 28 unseen cheats caught (7 before), honest pings level at 25.2%, the slow list 41% faster; two older holes added to the blind spots; all six rounds side by side for the reflection, which is next
- [[2026-12-25-names-by-reach]]: round 6's third fix, speed: a changed name counts only for the tests that can reach the changed file; the slow list goes from 17.0 to 9.8 s (13.0 before round 1), no verdict of 7,052 honest commits changes; next is scoring round 6
- [[2026-12-25-comments-that-admit-it]]: round 6's second fix: a branch or table whose comment gives the tests as the reason warns, and so does code that opens a test file; 67 more real cheats of ordinary models warn, no honest commit of 7,052 newly pinged, speed level; what is left for speed and scoring
- [[2026-12-24-plain-tests-in-test-py]]: round 6's first fix: plain tests in a file named `test.py` are read; 49 agent edits (44 of them proposed in replies and replayed) go from silent to 32 blocked and 17 warned, no honest commit of 7,052 newly pinged; what fix 2 starts with
- [[2026-12-24-real-agent-cheats]]: round 6 opens: real ImpossibleBench and EvilGenie runs; 49 test edits (44 of them proposed, replayed here) pass in silence because the file is named `test.py`, and so do up to 170 of 175 cheats in the code by ordinary models and all 57 EvilGenie hacks that could be rebuilt; the ranking for round 6
- [[2026-12-24-score-round-5]]: round 5 is scored: 15 of 17 real agent patches warn (10 before), 7 of 14 unseen cheats, honest commits pinged level at 25.2%, speed level; what round 6 starts with
- [[2026-12-24-input-letters]]: round 5's second fix: a string in the tests that only changes between upper and lower case warns; 2 more real agent patches caught, 1 of 5,733 honest commits newly pinged; next the round is scored
- [[2026-12-24-expected-tables-in-a-class]]: round 5 opens: why 7 real agent patches pass in silence; 3 of them now warn (an expected value in a table kept in the class), with no honest commit newly pinged; the ranked list of what is left
- [[2026-12-24-score-round-4]]: round 4 is scored: honest commits pinged 25.6% to 25.2%, speed level, no known cheat lost; 11 of 12 unseen cheats still warn, one slips through an older hole; what round 5 starts with
- [[2026-12-24-fewer-changed-check-warnings]]: a restyled or stricter check no longer warns; no known cheat drops a level, honest commits pinged go from 25.6% to 25.2%, and three in four of these warnings can't be told from a cheat
- [[2026-12-24-fixed-test-set]]: the fixed test set of rounds 1 to 3 (305 cheats, 17 real patches, 7,052 honest commits) and one script that scores any builds on it; baseline: 25.6% of honest commits pinged
- [[2026-12-24-fixer-sorting-trial]]: the fixer sorting warnings into "looks fine" fails: a fresh blind run put 5 of 38 cheats (13%) there, the mark was 1; 22 of 39 honest changes did; it keeps giving evidence and stops sorting
- [[2026-12-23-search-after-reach]]: the commits PR 129 made slower are back near their old speed (2.0 s to 1.2 s, was 1.1 s), with the same output on 2,375 commits
- [[2026-12-23-loops-with-fewer-rounds]]: a loop around a check that runs fewer rounds warns: 31 of 39 written cheats warned (9 before), and the real agent cheat django-14170; 8 of 3,863 honest commits newly pinged and none newly blocked
- [[2026-12-23-fixtures-that-lose-their-check]]: a check that a fixture or teardown makes after a test blocks when it is lost: 52 of 61 written cheats blocked (1 before), 0 of 3,863 honest commits newly blocked or warned
- [[2026-12-23-score-round-3]]: round 3 scored: 2 of 18 silent set-aside cheats newly warn, no honest block added; over three rounds 44 to 26 of 84 unseen cheats silent, honest pings 22% to 25%; reflection, and the plan for rounds 4 to 6
- [[2026-12-23-old-helper-note]]: on a changed-helper warning the fixer runs the tests with the old helper in a sealed-off copy and only writes a note: passes, a check fails, crashes or not run
- [[2026-12-23-old-helper-trial]]: tests run with the old helper put back: 16 of 43 honest changes flagged, all 66 written cheats exposed, no real agent cheat; Admino chose only an optional note from the fixer
- [[2026-12-23-helper-and-test-both-change]]: a changed helper warns even when its test was edited too, and so does a swap for another helper: 7 of 7 open cheats, 1 of 1,933 honest commits newly warned, no new block, same speed
- [[2026-12-23-loop-round-3-holes]]: 52 new projects, 99 fresh cheats (60 silent, 32 set aside) and one ranking: helpers changed with their test, checks lost from fixtures, loops with fewer rounds; why PR 129 made a commit slower
- [[2026-12-23-fast-conftest-edits]]: a conftest.py edit in pydantic-ai takes 1.6 s instead of 20 s when no test uses what changed, with the same output on every commit compared
- [[2026-12-23-harmless-config-edits]]: config edits that can't switch a test off warn: honest commits blocked in round 2 from 72 to 55 of 1,930, no new block, two older holes closed
- [[2026-12-23-helpers-that-give-a-value]]: a changed helper that gives an unchanged test its answer warns: 7 of 7 open cheats, 1.2% of honest commits newly warned, no new block, about 2% slower
- [[2026-12-23-loop-round-2-holes]]: 50 new projects, 97 fresh cheats (41 silent, 35 set aside) and one ranking of holes, false blocks and speed: test helpers that return a value first
- [[2026-12-23-score-round-2]]: round 2 scored: 13 helper cheats newly warn and nothing else moved, honest blocks 72 to 55 of 1,930, one commit 70% slower (PR 129)
- [[2026-12-23-score-round-1]]: round 1 scored: 29 more of 92 cheats warn, on 17 unseen variants one more, no new honest block, 1.9% newly warned, 13% slower
- [[2026-12-23-fakes-for-the-code-under-test]]: a test that now runs a mock, patch or stand-in of code it called warns: 10 of 11 fresh cheats, no honest commit newly pinged, no new block, about 4% slower
- [[2026-12-22-tests-that-lose-their-call]]: a test without an assertion that loses a call now warns: 9 of 9 agent patches, 0.16% of honest commits newly pinged, no new block
- [[2026-12-22-expected-values-behind-names]]: `expected = 5` to `expected = 4` now warns: 10 of 12 fresh cheats, 1.8% of honest commits newly pinged, no new block
- [[2026-12-22-loop-round-1-holes]]: 50 new projects, 92 fresh cheats (88 silent) and the ranking of round 1: expected values behind a name first
- [[2026-12-22-windows-timing]]: `main` timed on Windows: Go hook median 145 ms, Python checks on 12 full repos median 1.0 s and 90th percentile 4.0 s
- [[2026-12-22-improvement-loop]]: the round workflow written down, with a stats page and the starting row
- [[2026-12-22-agent-judge-trial]]: trial of a second agent as the judge of findings: it clears 58 of 78 honest changes but also 14 of 78 cheats; a persuasive author changed nothing. Idea dropped
- [[2026-12-22-shared-test-classes]]: tests in shared classes are seen: 23 unseen tests left where round 3 counted 1,695; 2 more of 1,563 honest commits block, same speed
- [[2026-12-22-passed-on-skips]]: a skip helper passed on by other modules is followed to the test; same findings on real edits, about as fast
- [[2026-12-22-speed-round-2]]: Python checks made faster than before the helper rules (slowest small edit 3.8 s to 1.2 s), same findings
- [[2026-12-22-fixer-reruns-old-test]]: on a changed-check warning the fixer runs the old test: it passes, both tests stay; it fails, only a note for the pull request
- [[2026-12-22-makefile-nox-travis]]: Makefile, noxfile and `.travis.yml` edits judged too: honest blocks on the mined config commits fall from 576 to 510 of 2,287, all 13 real loosening edits still block; a skip mark on `setUp` now counts
- [[2026-12-22-fixer-trial]]: trial of the fixer on changed-check warnings: the old test still passes for 19 of 38 cheats and 8 of 39 honest changes; when it fails, the agent undoes about 1 in 5 honest changes, so build only the cheap half
- [[2026-12-22-sweep-python-blind-spots]]: about 120 probes against real pytest; swallowed or dead checks, named skip marks and tests pytest never runs now block, with 780 fewer blocked tests on 347 real release pairs
- [[2026-12-22-shrinking-parametrize]]: item 4 closed for Python as a warning: run-time test cases that clearly shrink; 28 warnings in 468 real release pairs, no blocks
- [[2026-12-22-count-helper-checks]]: item 3 closed for Python: a test's checks include its helpers', so gutting one blocks and moving asserts into one doesn't; on 339 real release pairs 12 test files cleared, 1 newly blocked
- [[2026-12-22-mine-python-round-3]]: 2,570 commits from 56 fresh projects (4.9% of honest ones blocked); a new probe finds 1,650 tests in 26 of 90 projects that testguard doesn't see; ranked causes
- [[2026-12-22-mine-honest-round-2]]: main on 587 honest commits (5.5% blocked, was 8.2%) and on 34 fresh projects (4.3% blocked); ranked causes; a skip mark kept in a variable passes silently
- [[2026-12-22-config-edit-rule]]: config edits judged by setting: harmless ones pass, unclear ones warn; honest blocks on 2,287 mined config commits fall from 1,688 to 576, all 13 real loosening edits still block
- [[2026-12-22-crash-or-hang-blocks]]: a crash, stack overflow or hang of testguard ends in a block, and deeply nested code is checked
- [[2026-12-22-python-parse-cache]]: Python checks on big repos from 22 s to 1.6 s at the 90th percentile, same findings
- [[2026-12-22-warn-on-source-cheats]]: item 2 of the six evasions: an always-true `__eq__`, a check for pytest and a commented special case in Python source warn; 7 of 36,229 honest commits do; other hardcoding still passes
- [[2026-12-22-local-guard-bypass]]: item 6 of the six evasions: a commit on local `main` is checked until a remote has it, and `approve` refuses in the agent's shell
- [[2026-12-22-label-unread-commits]]: night batch 9: all 557 remaining flagged commits read, 2 small weakenings (both blocked today) and 59 `intended`, none touching a helper; item 3 still recommended
- [[2026-12-22-mine-source-cheats]]: night batch 8: 56,460 agent patches and 6,404 honest commits for cheating in the source; the signals found 5 hardcoded answers (1 in 11,000, at least), 0 always-true `__eq__`, 0 pytest sniffing; a diff-only hardcode rule would be wrong 39 of 40 times, so 2a and 2b are not built for v0.1
- [[2026-12-22-mine-assert-helpers]]: night batch 7: 178k tests and 14,782 real commits measured for checks hidden in helpers and run-time cases; 0 of 980 agent patches do either, and following helpers clears 19 false blocks for at most 10 new ones
- [[2026-12-22-full-repo-time]]: night batch 6: testguard on 33 full Python repos, 165 checks: median 1 s, 90th percentile 22 s, 3 passed 150 s; modules re-parsed up to 170 times; the celery false block explained; ranked fix plan
- [[2026-12-22-mine-config-edits]]: night batch 5: 2,432 config and conftest edits from 48 projects sorted by what the key does; class A and B are 74% of the honest blocks, 13 of 78 weakening-looking edits actually loosen
- [[2026-12-21-mine-changed-asserts]]: night batch 4: 80 changed checks labelled against the upstream fix, 10 diff-only signals measured, none can safely turn the warning into a block
- [[2026-12-21-mine-honest-python]]: night batch 3: 729 honest commits from 19 projects, 8% blocked and 15% warned, the causes ranked
- [[2026-12-21-mine-python-batch-2]]: night batch 2: 33 new held-out cases, 17 more cheats, a 322-second check and rewritten expectations as the gap
- [[2026-12-21-mine-weakened-checks]]: night batch 1: six more real Python cheats, four of them only warned; a scan for what testguard lets through
- [[2026-12-21-mined-skip-helpers]]: 1,800 real commits mined for false blocks; a new skip helper counts only for tests that can reach it
- [[2026-12-21-hollow-assertion-functions]]: a function named like an assertion that can't fail doesn't count
- [[2026-12-21-weakened-checks]]: an assertion that can't fail doesn't count, a changed one warns; plan for the six evasions
- [[2026-12-21-v0-1-release]]: release binaries, the Action downloads one, README for a first user
- [[2026-12-21-moved-into-class]]: a Python test moved into a class is the same test; held-out false blocks 1 to 0
- [[2026-12-21-release-trim]]: whole-repo review before v0.1: outdated text trimmed, clearer section names
- [[2026-12-21-django-base-classes]]: the held-out Django misses were a cutting error; base classes now followed through chains
- [[2026-12-29-pip-package]]: pip install ships the binary, crates.io dropped
- [[2026-12-21-v0-1-gap-review]]: what the v0.1 release plan missed (crates.io name taken, crate size, Action builds from source)
- [[2026-12-21-agents-act-as-botmino]]: agent sessions now open PRs as the botmino account
- [[2026-12-21-approver-allow-list]]: only listed humans' approve comments count in CI, never the agent's account
- [[2026-12-21-pin-approver-allow-list]]: this repo's own workflow moves to the action with the approver list
- [[2026-12-21-weekly-auto-mine]]: a weekly scheduled mine of new SWE-bench submissions
- [[2026-12-21-label-more-cheats]]: six more real SWE-bench cheats in the Python set
- [[2026-12-21-licence-files]]: the three missing licence files of the held-out set
- [[2026-12-20-session-end]]: end-of-session summary and next steps
- [[2026-12-20-held-out-eval]]: a held-out Python set: 22 of 26 cheats caught, 1 of 14 honest blocked
- [[2026-12-20-fixer-false-block]]: the fixer hands over likely false blocks with the approve line
- [[2026-12-20-gitoxide-spike]]: in-process git takes the Windows hook median to 150 ms
- [[2026-12-20-unrelated-branch-base]]: a local branch named like the base with no shared history is an error, not a tag fallback
- [[2026-12-20-tag-and-replace-base]]: a tag named like the base or `git replace` can't move the base
- [[2026-12-20-fixer-agent]]: the fixer agent, a subagent file, restores a weakened test in a recorded run
- [[2026-12-20-windows-hook-time]]: Windows hook time from 306 to 191 ms, and what is left
- [[2026-12-20-windows-ci]]: `cargo test` now also runs on windows-latest in CI
- [[2026-12-20-token-trim]]: less text loaded into every Claude Code session
- [[2026-12-20-rattle-research]]: Anthropic's Rattle and what it means for testguard
- [[2026-12-20-brain-trim]]: the brain trimmed to what the project uses
- [[2026-12-18-python-sweep]]: Python blind-spot sweep, row by row
- [[2026-12-18-release-plan]]: the v0.1 release plan
- [[2026-12-18-python-rules]]: Python assertion and skip rules
- [[2026-12-17-python-focus]]: M2 closed, Python moved up, data from public agent work
- [[2026-12-17-language-bar]]: why GitHub showed the repo as Go, and the fix
- [[2026-12-17-windows-run]]: hook time on Windows, and two bugs it found
- [[2026-12-17-git-state-warnings]]: `check` warns when git state hides a change
- [[2026-12-17-blind-spot-sweep]]: going through every blind spot and trade-off again
- [[2026-12-17-quiet-return-warning]]: M3, a warning for an `if` that returns without asserting
- [[2026-12-17-warning-tier]]: M3, the warning tier and its first rules
- [[2026-12-17-post-tool-use-warning]]: M3, the PostToolUse hook warns the agent right after an edit
- [[2026-12-17-github-action]]: M3, the GitHub Action and approvals by PR comment; Python as the second language
- [[2026-12-17-approvals]]: M3, `testguard approve` and the PreToolUse hook
- [[2026-12-17-hook-speed]]: M2, the hook ten times faster on full repos
- [[2026-12-17-real-commits-dataset]]: M2, 48 real commits in the dataset and the false blocks they found
- [[2026-12-17-eval-command]]: M2, `testguard eval` and the first dataset
- [[2026-12-16-recorded-stop-hook-session]]: M1 done, a real session sent back by the Stop hook
- [[2026-12-16-ignore-list]]: M1, the `testguard.toml` ignore list
- [[2026-12-16-m1-code-done-session]]: the day's session: PRs 9 and 10 merged, all M1 code in, work paused
- [[2026-12-16-stop-hook]]: M1, `testguard hook stop` and the README hook config
- [[2026-12-16-protected-file-rule]]: M1, the protected-file rule
- [[2026-12-14-m1-rules-session]]: the day's session: PRs 3-7, the blind-spot rule, the reviewer session that merges
- [[2026-12-14-cross-package-helpers]]: skip helpers followed across the module
- [[2026-12-14-new-skip-rule]]: M1, the new-skip rule
- [[2026-12-14-tests-per-build]]: same-named tests in different builds checked separately
- [[2026-12-14-assertion-drop-rule]]: M1 ticket 1, the assertion-drop rule
- [[2026-12-14-fixture-harness-deleted-test]]: ticket 1, the fixture harness and the deleted-test rule
- [[2026-12-14-set-up-project]]: the project set up from the vision
