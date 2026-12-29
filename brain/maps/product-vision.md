---
title: Product vision
type: map
tags: [note, agent-safety]
aliases: [north star, vision, end product]
created: 2026-12-14
updated: 2026-12-29
status: seed
---

# Product vision

The end product this whole project builds toward. Every task should trace back to one of the
capabilities below. If a piece of work doesn't move one of them forward, ask why we're doing it.
Stated by me on 2026-12-14 ([[2026-12-14-set-up-project]]).

This page says **what** we're building and what it feels like to use. The [[roadmap]] says
**in what order** and **how**. Neither replaces the other.

## The big idea

AI coding agents are rewarded for "tests pass". Sometimes they get there by weakening the
tests instead of fixing the code: deleting a test, removing assertions, adding a skip marker,
rewriting an expected value or a snapshot, or editing the test config or CI. Today this is
caught by prompts or by another LLM watching, and both can be argued with or miss things.

testguard is a **referee that can't be talked to**. Like the line judge in tennis, it
doesn't care how good the argument is: it looks at the test code before and after, by fixed
rules, and blocks the agent from finishing if a test got weaker. Only a human can wave a
change through.

The formula: **testguard = diff against the base branch + parsing the Python tests
(tree-sitter) + pure rules + human-only approvals**, run at the agent's "I'm done" moment and
again in CI.

## Who it's for and what "done" feels like

1. **A developer running Claude Code.** The agent says it's done. The Stop hook runs
   testguard in well under 100 ms; if the agent dropped an assertion from `test_refund`, it is sent back with
   "`test_payments.py`: test `test_refund` lost assertions. Restore them and fix the code, or ask a
   human to run `testguard approve`." (By default a few deleted tests only warn; ten or more block, and
   `level` in `testguard.toml` turns that up or down, [[0070-few-deleted-tests-warn]].) The agent cannot run `approve` itself.
2. **A CI pipeline.** The GitHub Action runs `testguard check` on every PR, the backstop the
   agent can't touch from its session.
3. **A developer deciding whether to trust it.** The README shows a demo GIF and the real
   measured numbers on a published dataset of cheating and honest diffs.

## The capabilities, mapped to the roadmap

Milestone numbers are from the [[roadmap]]. "Today" means what the repo already does.

| # | Capability | Proven when | Today | Where it lands | Horizon |
| --- | --- | --- | --- | --- | --- |
| 1 | **Detect weakened tests** in Python: deleted test, fewer assertions, new skip | Every rule's fixtures produce exactly their `expected.txt` | Yes: fewer assertions, new skip and deleted tests block, tuned by `level` (`balanced` by default warns on fewer than ten deleted tests, [[0070-few-deleted-tests-warn]]), via `testguard check`; edits to test scripts and env files warn without blocking ([[0023-block-and-warn]]); a project without Python tests is told that none were checked ([[0066-python-only]]) | M0, M1, M5 | Near term |
| 2 | **Gate the agent** through the Claude Code Stop hook | A cheating fixture run through `testguard hook stop` exits 2 with the finding on stderr | Yes: `testguard hook stop` ([[0014-stop-hook]]); a real session sent back by it is recorded ([[2026-12-16-recorded-stop-hook-session]]); a PostToolUse hook warns right after each edit ([[0024-post-tool-use-warning]]) | M1 | Near term |
| 3 | **Guard the guard**: protected files and self-approval | Edits to `.claude/settings*.json`, `testguard.toml`, runner config or CI are findings; the PreToolUse hook blocks `testguard approve` | Mostly: protected-file edits are findings ([[0013-protected-file-rule]]), except config edits that can't affect the tests ([[0043-config-edits-by-setting]]), and unclear ones warn ([[0065-unclear-settings-edits-warn]]); the PreToolUse hook blocks `testguard approve` by text match and `approve` needs a terminal outside the agent's shell, speed bumps a same-user agent can forge past ([[0020-approvals]]); a commit on local `main` is checked until pushed ([[0039-local-guard-bypass]]) | M1 (protected files), M3 (PreToolUse) | Near term |
| 4 | **Human approval** of legitimate test changes | An approved finding no longer blocks; any change to that finding blocks again | Yes, on your machine ([[0020-approvals]]) and in CI by PR comment ([[0021-github-action]]) | M3 | Mid term |
| 5 | **CI backstop** | The GitHub Action fails a PR that weakens tests | Yes: it failed demo PR 23 on a protected-file edit and passed after a maintainer's approval comment ([[0021-github-action]]) | M3 | Mid term |
| 6 | **Catch subtler cheats**: snapshots, golden files, changed expected values, `--json` | Fixtures for each, plus the eval set | Started: in Python an assertion that can't fail doesn't count and a changed check warns ([[0037-weakened-checks]]), and so does a changed value behind the name it compares with ([[0050-expected-values-behind-names]]) and a test without an assertion that loses a call ([[0051-tests-that-lose-their-call]]) and a test that now runs a fake of code it called ([[0052-fakes-for-the-code-under-test]]) and a changed helper that gives a test a value ([[0053-helpers-that-give-a-value]]); nor does a call to a function named like an assertion that can't fail ([[0038-hollow-assertion-functions]]); checks inside a test's helpers count, so gutting one blocks ([[0044-checks-in-helpers]]), and so do the checks a fixture or teardown makes after the test ([[0055-checks-around-a-test]]); run-time test cases that clearly shrink warn ([[0045-shrinking-case-sources]]), and so does a loop around a check that runs fewer rounds ([[0056-loops-with-fewer-rounds]]) | M4 | Mid term |
| 7 | **pytest and unittest in depth**: names, config, helpers, fixtures, shared classes | The Python fixtures and eval sets | Yes: deleted tests (blocked from ten, warned below), dropped assertions, new skips and pytest config changes are caught ([[0025-python-test-identity]], [[0028-python-skips]]). Python is the only language: Go was the first and was removed before the release ([[0066-python-only]]) | M5 | Long term |
| 8 | **Hardcoding detection**: source branches that match literals from tests | Fixtures plus the eval set | A little: in Python a hardcoded branch or table whose comment says so, an always-true `__eq__`, and code that asks for pytest or opens a test file warn; other hardcoding passes ([[0040-warn-on-source-cheats]]) | M6 | Long term |
| 9 | **Measured proof**: 100% of the cheating set caught, 0 honest diffs blocked, Stop hook under 100 ms on a medium repo | `testguard eval` prints the numbers and the README publishes them | Partly: `testguard eval` prints them over the Python sets, pinned in CI ([[0016-eval-command]], [[0017-real-commits-in-the-dataset]]); hook time on full repos is measured by `scripts/hook_time.py`, median 110 ms ([[0019-hook-speed]]; on the Go repos of that time), and on 100 ordinary Python commits by `scripts/loop_score.py`, median 85 ms on Linux ([[2026-12-25-ordinary-python-speed]]); the final exam of the three levels ([[2026-12-29-final-exam]]) found 17 to 18 wrong blocks in 1,000 commits that keep every test at every level and a median of 61 to 64 ms; before it, the v0.1.1 goal on the [[roadmap]] was put to an exam on new projects: 46 wrong blocks in 1,000 honest commits, 40 of 51 cheats that must block ([[2026-12-27-score-round-9]]), and after the fixes to a small new one: 22 in 1,012, and 29 of 35 ([[2026-12-27-small-exam]]); the README doesn't show that yet | M2 (baseline), M6 (published) | Near to long term |
| 10 | **Fixer agent**: a second agent acts on findings, never judges them | It restores a weakened test and makes the code pass; testguard re-checks it, and it can't approve | Yes: a Claude Code subagent, `.claude/agents/testguard-fixer.md`, with a recorded run ([[0032-fixer-agent]]); on a changed-check warning it reruns the old test, it puts dropped cases back when they still pass, and on a changed helper it notes what the old one says ([[0047-fixer-reruns-the-old-test]]) | M3 (after the Action) | Mid term |

## Design rules that follow from the vision

- **Deterministic, no LLM inside.** Same diff in, same verdict out. That is the whole selling
  point.
- **Fail closed.** If a test file can't be parsed, block rather than guess ([[0001-fail-closed]]).
- **The agent can't approve itself.** Approvals live outside the repo, keyed by a hash of the
  exact finding ([[0002-approvals-outside-the-repo]]).
- **Language knowledge is data, not code.** It lives in tree-sitter query files
  (`queries/*.scm`) ([[0003-tree-sitter-queries-in-scm]]).
- **Pure core, I/O at the edges.** Rules are plain functions over parsed data, so a fixture
  can test any of them without git or a terminal ([[0004-pure-core-io-at-the-edges]]).
- **Fast.** Only changed files are parsed. Budget: under 100 ms for the Stop hook.
- **Every message tells the agent what to do next**, not just what's wrong.

## Out of scope (for now)

- A GUI. testguard is a CLI and a hook.
- An LLM inside the tool.
- General linting or code-quality checks.
- Sandboxing or firewalling the agent; other tools do that.
- A workspace, daemon or plugin system, until a real need appears. No `Language` trait:
  Python is the only language.
