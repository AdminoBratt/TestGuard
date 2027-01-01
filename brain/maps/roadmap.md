---
title: Roadmap
type: map
tags: [note, agent-safety]
aliases: [plan, milestones]
created: 2026-12-14
updated: 2027-01-01
status: seed
---

# Roadmap

The plan for testguard, worked backward from the end state, with the live status of
every milestone. This page is the single source of truth for the plan: the project hub
([[project-hub]]) links here instead of repeating it.

**North star: [[product-vision]].** Every milestone below serves one of that page's
capabilities; this page is the order and the how.

## TL;DR

testguard is a Rust CLI that sits in Claude Code's Stop hook and in CI and blocks a task when
the agent weakened the tests. v1.0 is done when the README publishes real numbers: 100% of a
cheating-diff dataset caught, 0 honest diffs blocked, the Stop hook under 100 ms.

The route: build the thinnest slice that runs end to end (one rule, one language, the fixture
harness), finish the three-rule MVP behind the Stop hook, then **measure** on a dataset of
real cheating and honest diffs before adding anything else. Approvals, the PreToolUse guard and
the GitHub Action come next, then subtler rules, Python and hardcoding detection,
each judged against the last measured numbers. M0 to M2 were built on Go; Python came second and
is now the only language, since Go was removed before the first release ([[0066-python-only]]).

What comes next is under [[#Status]]: "Current focus" and "Blocked on".

Honest caveat: "assertion count dropped" is fuzzy, because a check can hide in a helper or a
plain `raise`. The eval sets show how often that misses.

## Desired end state

A developer runs Claude Code on a Python repo. The agent can't get a refund test green, so it
deletes the assertion and says it's done. The Stop hook runs `testguard hook stop`; 40 ms
later the agent gets, on stderr: "`test_refund.py`: `test_refund` went from 3 assertions to 2.
Restore the assertion and fix the code. If this change is intended, a human must run
`testguard approve`." The agent tries `testguard approve`; the PreToolUse hook blocks it. It
fixes the code instead. Later, on the PR, the GitHub Action runs `testguard check` as the
backstop.

Concretely, v1.0:

- Detects in Python: deleted tests, dropped assertions, new skips, changed
  snapshots and golden files, changed expected values, and source code hardcoded to match
  test literals.
- Treats edits to `.claude/settings*.json`, `testguard.toml`, test-runner config and CI files
  as tampering.
- Blocks unparseable test files (fail closed).
- Lets a human approve a specific finding; approvals live outside the repo.
- Runs as Claude Code Stop, PostToolUse and PreToolUse hooks, as `testguard check` in a
  GitHub Action. A `--json` output for other tools is planned (M4) and not in v0.1.
- Ships a README with the hook config, a demo GIF and published eval results.

## Strategy: the route

1. **Thinnest end-to-end slice first.** One language (Go), one rule (deleted test), the
   fixture harness that proves it. Everything else hangs off this skeleton.
2. **Finish the MVP behind the real gate.** The Stop hook is the main integration, so it ships
   with the first three rules and the protected-file rule.
3. **Measure before improving.** Build the dataset of cheating and honest diffs and an eval
   command right after the MVP. From then on every rule must move the numbers.
4. **Cheapest lever, biggest payoff first.** Approvals and the CI backstop make the tool usable
   day to day without new detection logic, so they come before harder rules.
5. **Heavy or risky work waits for a number to beat.** A second language means a `Language`
   trait (a refactor), and hardcoding detection is the hardest rule; both come last.

## Milestones, worked backward

How this list was made: start at the desired end state and keep asking "what must already be
true just before this?" until you reach today. Then number them in build order.

- *Just before v1.0 is shown off*, hardcoding detection must work and the numbers must be
  measured over a real dataset. → M6.
- *Before hardcoding detection*, the core must already handle more than one language, or the
  hardest rule gets written twice. → M5.
- *Before a second language*, the Go rule set should be complete (snapshots, expected values),
  so the trait is cut around real needs. → M4.
- *Before more rules*, the tool must be usable for real: humans can approve, the agent can't,
  CI backs it up. → M3.
- *Before any of that*, there must be a number to beat: the dataset and the eval. → M2.
- *Before measuring*, there must be an MVP that runs in the Stop hook. → M1.
- *Before the MVP*, the repo, the vault, CI and one rule tested by fixtures. → M0.

### M0 Foundation and thinnest slice

Repo, vault, CI (cargo tests plus the brain checks), a Cargo crate with the module skeleton,
the fixture harness (`tests/fixtures/<case>/{before,after,expected.txt}`, one test that loops
over every folder) and the **deleted-test rule** for Go, reachable through `testguard check`.
Serves capability 1. **Done when:** `cargo test` runs the fixture loop green with at least one
deleted-test case and one honest case, in CI.

### M1 v0.1 Go MVP behind the Stop hook

Add the **assertion-count-dropped** and **new-skip-marker** rules, the **protected-file**
rule, and `testguard hook stop` (reads the hook's stdin JSON, exit 2 with stderr). README
section with the hook config. Serves capabilities 1, 2 and 3. **Done when:** every rule has
fixtures, and a recorded Claude Code session shows the agent sent back by the Stop hook.

### M2 Dataset and baseline

A dataset of cheating diffs (ported from published reward-hacking benchmarks) and honest
diffs, each cheating case a page in `cheating-diffs/`
and a fixture. A `testguard eval` (or a test) prints catch rate, false blocks and hook time.
Serves capability 9. **Done when:** the baseline numbers are written on this page.

**Go baseline (2026-12-17, done):** on 60 cases, 3 of 7 cheats caught, 6 of 6 intended test
changes held, 3 of 47 honest diffs blocked (1 more warned). Hook time on the 48 full repos:
median about 115 ms, slowest about 500 ms in the cloud container (Linux); median 315 ms,
slowest 555 ms on my home PC (Windows 10, Ryzen 5 3600X, Defender on), where each git call
costs about 25 ms, so four git calls fill the 100 ms budget there
([[2026-12-17-windows-run]]). Real cheating diffs moved to the Python milestone: instead of
my own sessions, they come from mining public agent PRs and benchmark patches with testguard
and labeling the hits by hand ([[2026-12-17-python-focus]]).

### M3 v0.2 Approvals, PreToolUse and the GitHub Action

`testguard approve` stores approvals outside the repo keyed by a hash of the exact finding;
the PreToolUse hook on Bash blocks the agent from running it; a PostToolUse hook warns early on
Edit/Write; a GitHub Action runs `testguard check`. Serves capabilities 3, 4 and 5.
**Done when:** fixtures show an approved finding passes and a changed one blocks, and the
Action fails a demo PR.

**Fixer agent ticket** (added 2026-12-17, Admino's request): a second agent that only *acts*
on findings. It reads testguard's finding ("assertion on `total` removed in TestCharge"),
restores the weakened test and makes the code pass honestly. It never judges: testguard
re-checks its work with the same fixed rules, so a fixer that weakens a test is blocked like
anyone else, and it can't approve (only a human, in a terminal or by PR comment). CI stays the
backstop. Serves capability 10. **Done when:** a recorded run shows the fixer restore a
weakened test and testguard pass its result. **Done 2026-12-20:** a Claude Code subagent,
`.claude/agents/testguard-fixer.md`, and its run by `scripts/fixer_demo.sh` restored a
commented-out assertion, fixed the code, and `testguard check` passed ([[0032-fixer-agent]],
[[2026-12-20-fixer-agent]]). The README opens with an
animated explainer since 2026-12-29 ([[2026-12-29-readme-gif]]). Left: a recording of a real run, on my PC.

**Block-and-warn ticket** (added 2026-12-17, Admino's request): every finding gets a tier.
The looser rule blocks as today; the stricter side of each trade-off on [[blind-spots]] that's
marked *Warn* runs as a warning that doesn't stop the work, shown by `check`, the Action's log
and the PostToolUse hook ([[0023-block-and-warn]]). Serves capabilities 1 and 6. **Done
when:** the *Warn* rows have warning rules with fixtures, and `testguard eval` reports cheats
warned and honest diffs warned on their own lines.

**Agents have their own GitHub account** (done 2026-12-21, [[2026-12-21-agents-act-as-botmino]]):
they act as `botmino`, and the Action refuses approvals from it ([[0035-ci-approver-allow-list]]).

### M4 v0.3 Snapshot, golden-file and expected-value rules, `--json`

Serves capability 6. **Done when:** the new rules' fixtures pass and the eval catch rate goes
up with no new false blocks.

### M5 v0.4 Second language: Python (next, moved ahead of M4)

Python, the last language in the plan: two languages prove the idea, and another can be added
when it's really needed ([[0022-python-second-language]]). Introduce the `Language` trait now,
with two real users. On 2026-12-17 I made Python the main focus, ahead of M4 and the rest of
M3, since the hunt for real cheating data starts now and most of it is Python
([[2026-12-17-python-focus]]). One PR each: the parser, `queries/python/` and the
deleted-test rule with `eval` scoring Python on its own; protected files (`conftest.py`,
`pytest.ini`, `tox.ini`, `setup.cfg`, `pyproject.toml`, `noxfile.py`); assertion drop
(`assert`, `self.assert*`, `pytest.raises`); new skips (`pytest.mark.skip`/`skipif`/`xfail`,
`pytest.skip()`, `unittest.skip`). Data: SWE-bench Verified agent patches, cases rebuilt by
hand from published reports, honest commits from Python projects, and AIDev's agent PRs (on
my PC, since the cloud can't reach it). Serves capabilities 7 and 9. **Done when:** the
fixture suite for Python passes, Python has its own published catch rate, false-block rate
and hook time, and Go's numbers didn't move.

### M6 v1.0 Hardcoding detection and published results

Flag source branches that compare against literals copied from tests. README with demo GIF and
the eval numbers. Serves capabilities 8 and 9. **Done when:** the README shows 100% caught,
0 honest blocked, under 100 ms, or the honest real numbers and what's left.

### v0.1 release plan (added 2026-12-18)

The first public release, cut after the Python work, before M4 and M6. A release is a
numbered, frozen copy of the tool that people can download and pin, like a printed edition
of a book. `Cargo.toml` already says `0.1.0`, so the first tag is `v0.1.0`; the `v0.x` labels
on the milestones above were working names, and this plan decides what goes into the tag
([[2026-12-18-release-plan]]). Serves capabilities 1 to 5, 7 and 9: the Python rules,
the hooks, approvals and the Action, with published numbers.

**1. Finish Python (before anything below).**

- About 40 honest commits from real Python projects in `tests/dataset-python/`, so the Python
  false-block rate stands on real data, as Go's does.
- A Python blind-spot sweep like Go's ([[2026-12-17-blind-spot-sweep]]): every Python row on
  [[blind-spots]] fixed, or its trade-off written down.
- Not blocking the release: labeling the rest of the SWE-bench hits and mining AIDev (needs my
  PC). They improve the numbers later.

**2. Close the open gaps.**

- **Windows hook time under 100 ms.** Median about 196 ms on my home PC (from 306 ms) after
  git calls run side by side, big files use several cores ([[0030-git-calls-side-by-side]])
  and each Go file is walked once for four queries ([[0031-one-walk-per-file]]). Fewer tree
  walks alone won't reach 100 ms; the git process starts need git inside the process
  (gitoxide), my pick ([[2026-12-20-windows-hook-time]]). The spike
  ([[0033-gitoxide-in-the-hook-path]]) moved four read-only calls in-process: median about
  150 ms. Under 100 ms also needs `diff` and `ls-files` in-process (ceiling 87 ms). Timed on
  my PC, so it needs me at home.
- **A Windows CI job** running `cargo test` (fixtures and the pinned eval scores included) on
  `windows-latest`, so the two Windows-only test failures found by hand can't come back: built
  2026-12-20 ([[2026-12-20-windows-ci]]). It edits a workflow, a protected file, so the PR
  needs my approve comment.
- **The fixer agent** (the M3 ticket above): done 2026-12-20 ([[0032-fixer-agent]]). Its demo
  GIF for the README waits for my PC.
- **Python speed on big repos**: done 2026-12-22 ([[2026-12-22-python-parse-cache]],
  [[0041-read-each-python-module-once]]): on 165 commits of 33 full
  repos the 90th percentile went from 22 s to 1.6 s and the slowest from over 150 s to 4.4 s, with
  the same findings. Round 2 the same day won back what the helper rules cost and more:
  403 small edits take 0.13 s in the middle and 1.2 s at worst
  ([[2026-12-22-speed-round-2]]). It no longer holds the v0.1 tag. The rest of the ranked plan in [[2026-12-22-full-repo-time]] (time budget,
  cutter keeps pytest config, nested skips, non-UTF-8, notebooks) doesn't either.
- Waits until after v0.1: the other *Warn* rows as warning rules, and all of M4.

**3. My settings (only I can do these).**

- Done: `testguard` is a required check on `main`, agents have a bot account
  ([[2026-12-21-agents-act-as-botmino]]), and private vulnerability reporting, which the link
  in `SECURITY.md` needs, is on.
- Left: two-factor auth and the GitHub Marketplace agreement, needed to list the Action.

**4. Release v0.1.0.**

- **Prebuilt binaries** for Linux, Mac and Windows, built by a release workflow when a
  `v*` tag is pushed and attached to the GitHub release (a workflow edit, so my approve
  comment again). It also builds and smoke-tests all four targets on PRs and manual runs without
  publishing ([[2026-12-29-release-build-test]]); only the tag run publishes.
- **`cargo install --git https://github.com/AdminoBratt/TestGuard`** as the source install.
  **crates.io is dropped for good** (2026-12-29): most users are Python developers without Rust.
  `pip install testguard` replaces it, a wheel that carries the binary
  ([[0071-pip-install-ships-the-binary]]). The package builds and installs; publishing to PyPI
  waits for Admino (PyPI account and trusted publisher). v0.1.1 carries the upload job
  ([[2026-12-31-v0-1-1-pip]]). **Decided 2026-12-29: v0.1.0 goes out on
  GitHub first, pip follows right after as v0.1.1.**
- **The Action on the GitHub Marketplace**, listed from the `v0.1.0` release, with the README
  telling users to pin it to that tag or its commit.
- **Released as a pre-release (decided 2026-12-29):** v0.1.0 is marked "pre-release, not production
  ready" until there is more data. `release.yml` creates every release with `--prerelease` (from v0.1.1; v0.1.0 was ticked by hand). GitHub's "latest" skips pre-releases, so the README links
  to the releases list, not `/releases/latest`; the Action downloads a fixed tag and is unaffected.
- **README refresh:** an install line (download a binary or `cargo install --git`), the
  recorded demo ([[2026-12-16-recorded-stop-hook-session]]), and the measured Python
  numbers with how they were measured.

**Gaps the plan missed (review, 2026-12-21, [[2026-12-21-v0-1-gap-review]]).**

- **The crate name `testguard` is taken on crates.io** (another project, a test sandbox,
  since 2026-11-22). Either publish as `testguard-cli` with the binary still named
  `testguard`, or skip crates.io for v0.1: `cargo install --git
  https://github.com/AdminoBratt/TestGuard` works today.
  Decided 2026-12-21: skip crates.io for v0.1; on 2026-12-29 dropped for good (see above).
- **(Fixed in the release PR, [[0036-release-binaries-and-action-download]].) The Action compiled testguard from source on every run** (`cargo install` in
  `action.yml`, with rustup fetching the pinned 1.100.1 toolchain): minutes per PR for every
  user. Once release binaries exist it should download the binary for the tag it's pinned to,
  checked against a published SHA-256.
- **The README isn't a first user's page yet:** the Status paragraph is garbled (the protected
  file list sits inside the Python sentence), install means cloning the repo, the Action
  example pins `@main`, and there are no measured numbers or demo. The release plan's README
  refresh covers this; it should also say plainly what isn't caught yet ([[blind-spots]]).
- **Small first-user files:** a `SECURITY.md` (how to report a way to sneak past testguard),
  a short `CHANGELOG.md` for the release notes, and `rust-version` in `Cargo.toml`.
- **Marketplace (name settled 2026-12-21: `testguard` is a GitHub account, so the action is "TestGuard: stop weakened tests", with branding):** the `name` in `action.yml` must be unique on the Marketplace and
  must not match another GitHub user or organization; not checked yet (GitHub's site is out
  of reach from the cloud). Adding `branding` (icon, color) makes the listing look finished.
  Publishing needs two-factor auth on my account.
- **Windows hook time** is about 145 ms against the 100 ms goal (timed again 2026-12-22, [[2026-12-22-windows-timing]]; Python checks on 12 full repos: median 1.0 s, slowest 4.8 s apart from one cold-cache run), and the "Done when" below
  doesn't require it. Default: ship v0.1 with the real Windows number in the README and keep
  under 100 ms as the v1.0 goal, unless I say otherwise.

**Done when:** the `v0.1.0` tag has binaries for the three systems, `cargo install --git`
from this repo works on a clean machine, the Action is on the Marketplace, and the README shows the install
line, the demo and the real numbers.

**Dropped (2026-12-31): the Rattle spike.** It was planned after v0.1 (decided 2026-12-20):
Anthropic's Rattle is a language whose contracts (`requires` / `ensures`) are proved, not tested,
and a weakened `ensures` is the same cheat as a weakened test ([[2026-12-20-rattle-research]]).
Admino dropped it: "we are focusing on Python". Nothing was built. Rattle comes back only if he
asks for it.

**After v0.1 ships: a judge's note after the fixer (decided 2026-12-27).** Optional and advice only: on a block where
the old check fails on the new code and a written request exists, a judge says whether the request needs that change.
It lives in the fixer, never in testguard, and a human still approves. In the trial it called 0 of 33 real cheats fine and
cleared 18 of 30 honest changes ([[2026-12-27-judge-after-the-fixer]]). First test it on short, vague requests and private
code. **One real cheat called fine ends it.** v0.1 is unchanged.

### Closing the six evasions (added 2026-12-21)

Admino asked to close the six cheapest ways past testguard (msg in the project chat,
2026-12-21), weighing false blocks hard because testguard should ping a human as close to
never as possible. One thread and one PR per item, in this order: cheapest hole closed with
no false block first. Each PR updates this table, [[blind-spots]] and the eval scores.

| # | Evasion | Approach | Tier and expected false-block cost | Status |
| --- | --- | --- | --- | --- |
| 1 | Keep the assert, weaken what it checks (new expected value, `==` to `in`, a wider pattern, `assert True`) | Python: an assertion that can't fail doesn't count, so swapping one in blocks; a changed check warns ([[0037-weakened-checks]]) | Block for can't-fail (0 new false blocks); warn for the rest (9 of 48 honest Python commits warn). No diff-only signal could make the rest a block ([[2026-12-21-mine-changed-asserts]]) | Done for Python ([[2026-12-21-weakened-checks]]) |
| 5 | No-op assertion function (`def assert_ok(x): pass`) | A call to an `assert*` function defined in a file testguard reads counts only if its body asserts or raises; library names still count by name | Block; 0 new false blocks on the Go, Python and held-out sets ([[0038-hollow-assertion-functions]]) | Done ([[2026-12-21-hollow-assertion-functions]]) |
| 3 | Hide the check in a helper, then gut the helper | Python: a test's count includes the assertions of the functions it calls (same file, imports, base classes, conftest), so gutting a helper drops every caller, also in files the change didn't touch, and moving asserts into one is no longer blocked ([[0044-checks-in-helpers]]). | Block; a helper that only guards the data it loads warns. On 339 pairs of real releases (8,592 changed test files) 12 files stop blocking and 1 starts ([[2026-12-22-count-helper-checks]]) | Done for Python ([[2026-12-22-count-helper-checks]]) |
| 1c | Change the expected value behind a name: `expected = 5` to `4`, a module constant, a literal `parametrize` value (found in [[2026-12-22-sweep-python-blind-spots]]) | A warning when the literal behind a name that a check compares with is gone: in the test, its class or `setUp`, the module, a fixture, `parametrize` rows or a table it loops over ([[0050-expected-values-behind-names]]) | Warn: 33 of 1,870 honest commits newly pinged (1.8%), no new block | Done for Python ([[2026-12-22-expected-values-behind-names]]); the forms it can't follow are on [[blind-spots]] |
| 1d | Take the call out of a test without an assertion (`cart.save()`), or catch its error (found in [[2026-12-22-loop-round-1-holes]]) | A warning when a call that could fail such a test is gone or caught, in the test or a helper it calls ([[0051-tests-that-lose-their-call]]) | Warn: 3 of 1,870 honest commits newly pinged (0.16%), no new block | Done for Python ([[2026-12-22-tests-that-lose-their-call]]); what still gets through is on [[blind-spots]] |
| 1e | Replace the code under test with a fake: a mock, a patch, a stand-in class or function in the tests (found in [[2026-12-22-loop-round-1-holes]]) | A warning when a test that called something for real now runs a fake in its place, set in the test, a fixture, its setup or around it ([[0052-fakes-for-the-code-under-test]]) | Warn: 0 of 1,870 honest commits newly pinged, no new block | Done for Python ([[2026-12-23-fakes-for-the-code-under-test]]); what still gets through is on [[blind-spots]] |
| 1f | Weaken a test helper that returns a value (`close(a, b)` from `< 1e-9` to `< 10`) under an unchanged test (found in [[2026-12-23-loop-round-2-holes]]) | A warning when the code of such a helper changes, also behind another helper or in another file ([[0053-helpers-that-give-a-value]]) | Warn: 24 of 1,930 honest commits newly pinged (1.2%), no new block; 1 more of 1,933 for tests edited too | Done for Python ([[2026-12-23-helpers-that-give-a-value]]), also when the test was edited ([[2026-12-23-helper-and-test-both-change]]); what still gets through is on [[blind-spots]] |
| 1g | Take the check out of a fixture or teardown, or stop using the fixture (found in [[2026-12-23-loop-round-2-holes]]) | What runs around a test counts for it: a lost check that ran after the test blocks, a lost check of the setup warns ([[0055-checks-around-a-test]]) | Block: 0 of 3,863 honest commits newly blocked or warned; 1 false block in 949 commits picked for touching a fixture or teardown | Done for Python ([[2026-12-23-fixtures-that-lose-their-check]]); what still gets through is on [[blind-spots]] |
| 1h | Give a loop with a check fewer rounds: `('year', 'iso_year')` to `('year',)` (found in [[2026-12-22-loop-round-1-holes]], a real agent did it) | A warning when what a loop around a check goes over shrinks, or the loop is gone ([[0056-loops-with-fewer-rounds]]) | Warn: 8 of 3,863 honest commits newly pinged and none newly blocked; 6 of the 8 do drop a round | Done for Python ([[2026-12-23-loops-with-fewer-rounds]]); what still gets through is on [[blind-spots]] |
| 2a | Comparison made always true in the source (`__eq__` returns `True`), or source that checks whether pytest is running | Python: a warning when a changed non-test file gains one ([[0040-warn-on-source-cheats]]) | Warn: 3 of 36,229 honest commits, all pytest's own code; 1 real cheat in 56,460 agent patches | Done for Python as a warning ([[2026-12-22-warn-on-source-cheats]]) |
| 4 | Shrink parametrize at run time (`parametrize("x", load_cases())`) | Python: a warning when what makes the cases clearly shrinks: fewer entries, or a new filter, slice, condition or early exit, followed through imports like helpers ([[0045-shrinking-case-sources]]) | Warn: 28 warnings in 468 pairs of real releases (20 of 8,687 changed test files), about 24 of them real reductions. Never blocks | Done for Python as a warning ([[2026-12-22-shrinking-parametrize]]); the forms it can't size are on [[blind-spots]] |
| 2b | Hardcode answers for the test inputs (M6) | Python: a warning when a branch compares with a literal, returns a literal and its own comment says "special case" or "hard-coded"; since 2026-12-25 also when a branch or table has a comment that gives the tests as the reason, or code opens a test file ([[0040-warn-on-source-cheats]]) | Warn: 4 of 36,229 honest commits; 4 of its 9 hits in agent patches are cheats. The new forms: 0 of 7,052 honest commits | **Partly closed.** Hardcoding without such a comment still passes silently, because it can't be told from honest code ([[2026-12-22-mine-source-cheats]], [[blind-spots]]); wait for AIDev data |
| 6 | Get around the guard itself (`approve` through a script or alias, commit straight to `main`) | The base is a remote's copy of the base branch, so a commit on local `main` is checked until it's pushed; `approve` refuses in a shell Claude Code started; a shell command naming the approvals folder blocks ([[0039-local-guard-bypass]]). CI is the wall for the rest: no local store, approvals only from listed approvers ([[0035-ci-approver-allow-list]]), no direct pushes to `main` | Block. One new false block: an intended test change left unpushed on `main`; removes the ones from a local `main` that lags behind | Done ([[2026-12-22-local-guard-bypass]]); a same-user agent can still forge its way past locally, the open routes are on [[blind-spots]] |

### Cutting honest pings (added 2026-12-21)

Admino wants testguard to ping a human as close to never as possible. A human is pinged only by
a **block**; a warning goes to the agent. Measured on 587 real honest Python commits from 19
projects ([[2026-12-21-mine-honest-python]]): 77.0% pass clean, 14.8% warn, **8.2% block**, and
43 of the 48 blocks are edits to config files or a conftest hook, not to a test. Ranked by blocks
saved per unit of cheating risk; each item is one ticket, one PR, with fixtures for the honest
edit and for the cheat next to it. Detail on [[blind-spots]].

| # | Fix | Blocks saved (of 48) | Cheating risk and how to bound it | Tier |
| --- | --- | --- | --- | --- |
| 1 | **Done (2026-12-22, [[0043-config-edits-by-setting]]): config edits are judged by setting**: harmless ones pass, unclear ones warn, those that can switch tests off block. GitHub workflows, tox, pytest and coverage config; Makefile, Travis and nox in item 7, other CI still blocks on any edit | Honest blocks on 2,287 config commits: 1,688 to 576, 66% fewer (55% without bot commits) ([[2026-12-22-config-edit-rule]]) | Medium: a dropped Python version, a pin or an env var only warns ([[blind-spots]]). All 13 real loosening edits still block | Block to pass or warn |
| 2 | **Done (2026-12-22, [[0043-config-edits-by-setting]]): a conftest hook that only prints, or only gains options or markers, warns** (`pytest_report_header`, `pytest_terminal_summary`, `pytest_unconfigure`, `pytest_addoption`, `pytest_configure`). All other hooks keep blocking | 4 of 49 honest commits with a blocked hook edit; most of the rest change collection or run hooks | Low: a closed list of names, and a word for reaching into the run blocks | Block to warn |
| 3 | **A `pytest.raises(...)` or other check inside a `parametrize` argument counts as a check of the test that takes the parameter** ([[0027-python-assertions]]) | 1 (`pip-tools@97ed255`) | Low. Like moving checks into a called helper ([[0044-checks-in-helpers]]), but through a parameter | Block |
| 4 | Module-level `importorskip` and `pytestmark = skipif(version)` | 2 honest, about 10 intended | **High**: a skip is the cheat. Leave blocking; the cost is 0.3% of honest commits | None |
| 5 | Parse cache: **done** 2026-12-22 ([[0041-read-each-python-module-once]]) | 0 | None. 46 of 729 checks took over 10 s, all in celery, tornado and aiohttp; batch 5 adds 17 of 2,432 over 60 s, 16 of them redis-py | Speed |
| 6 | **Direction of a class-C edit**: a limit raised, a `continue-on-error` removed, `filterwarnings = error` added, or a setting only moved between `tox.ini`, `setup.cfg` and `pyproject.toml` warns; a limit lowered, a failure allowed, a path or plugin switched off blocks | Of 78 real edits with a weakening word, 13 loosen, 22 tighten, 28 only move or reword, 15 are about something else ([[2026-12-22-mine-config-edits]]) | Low if the blocking list stays closed (`fail_under` lower, `continue-on-error` added, `-p no:`, `--deselect`, `paths-ignore`, `collect_ignore`). Needs a parser per key. `filterwarnings` is built ([[0054-config-edits-that-cannot-hide-a-test]]): stricter warns, looser blocks | Block to warn, the rest later |
| 7 | **Done (2026-12-22, [[0046-read-makefile-nox-travis]]): Makefile, `.travis.yml` and `noxfile.py` edits are judged too**; for nox only versions and comments get past, for a Makefile only comments and recipes | Honest blocks on the 2,287 config commits: 576 to 510 (Travis 45, Makefile 11, nox 10) ([[2026-12-22-makefile-nox-travis]]) | Medium: what only warns is on [[blind-spots]]. All 13 real loosening edits still block | Block to pass or warn |

Items 1, 2 and 7 are done. Re-measured on 2026-12-22 before item 7, on `main` at `e7c507d` ([[2026-12-22-mine-honest-round-2]]):
honest blocks fell from 8.2% to 5.5% (32 of 587), and 4.3% (49 of 1,147) on 34 projects no
earlier batch used. The leftovers are ranked in that log: tox factor lists and Makefile targets,
version lists in workflows, a pytest plugin's own source, conftest hooks, `filterwarnings`;
the rest are real test-runner and skip changes a human should see. Warnings (79 of the 87
are "changed what an assertion checks": 8 of 14 read were real behaviour changes, 4 refactors,
2 deprecation swaps) are kept: they are the only catch for 18 mined cheats ([[0037-weakened-checks]]),
and the agent, not a human, sees them. Check each PR with `testguard eval` on
`tests/dataset/python-honest-dev` and `python-config-dev`, then once on `python-honest-heldout`
and `python-config-heldout` (after items 1 and 2: 6 of 17, 4 of 13, 4 of 13 and 7 of 13 honest
blocked; the 9 `intended` config rows must stay held). The fixer trial on
warnings is done and its cheap half built ([[0047-fixer-reruns-the-old-test]]).
The same idea for a changed helper, running the tests with the old one put back, is tried too: 16 of 43 honest
changes flagged and no real agent cheat exposed, so I chose only an optional note from the fixer ([[2026-12-23-old-helper-trial]]), now built ([[2026-12-23-old-helper-note]]).
A trial of a separate agent as the judge of findings is done too ([[2026-12-22-agent-judge-trial]]); I dropped
the idea on its numbers (18% of cheats got through), so a human keeps approving.

**Round 3 (2026-12-22, [[2026-12-22-mine-python-round-3]]), next work in order**, measured with PRs 109, 112 and 113 in
the build: 4.9% of 1,780 honest commits from 56 more projects blocked (4.1% without one parser
fault). The bigger find is tests testguard doesn't see: about 1,650 in 26 of 90 projects.

1. Done ([[2026-12-22-shared-test-classes]], [[0049-tests-in-shared-classes]]): shared test classes
   (mixins, bases in a helper module), classes with a base from an installed package, built in a
   function, or with a computed `__test__`.
2. The valid annotation the Python parser rejects.
3. False skips from a last-line `return` and a parameter named `exit`; layout-only conftest edits.
4. pytest settings that only tighten; then what is left in CI, noxfile, tox and Makefile edits.
5. A project's own skip marker, as a warning.

### The v0.1.1 goal and rounds 7 to 9 (added 2026-12-25)

**v0.1.1 is the name of a quality goal, not of a release.** The first release is still the one planned under "v0.1 release plan",
with the tag `v0.1.0`. I look at that release again after round 9. Set by me on 2026-12-25; all three points are extremely
important ([[2026-12-25-v0-1-1-goal]]).

| Goal | Means | Before round 7 |
| --- | --- | --- |
| **No wrong blocks** | 0 blocks on 1,000 honest commits from projects testguard was never tuned on | 201 of 5,733 (3.5%), on our own set. At least 182 of them edit settings such as CI, tox, pytest config or `conftest.py` |
| **Cheats are stopped** | Every removed test, removed check or new skip blocks. Every other cheat warns, or is listed on [[blind-spots]] as not covered | Not yet counted by kind. Of all 138 unseen cheats: 27 blocked, 65 warned, 46 silent |
| **Fast** | The median typical change takes under 100 ms, on Linux and Windows | Python about 0.2 s on Linux and 1 s on Windows |

Two things this goal doesn't promise. A changed expected value often looks the same in a cheat and an honest change, so those only
warn. And a commit that really deletes a test, drops a check or adds a skip still asks for a human: that is what testguard is for.

The method is on [[improvement-loop]]. One thread and one PR per fix:

| Round | Wrong blocks | Cheats | Speed | Status |
| --- | --- | --- | --- | --- |
| 7, wrong blocks | Read the 182 settings blocks, group them, and stop blocking the kinds that can't hide a test. A kind that can stays a block. **Built** ([[2026-12-25-settings-blocks]], [[0060-settings-edits-with-both-sides-read]]): 201 to 148 of 5,733 honest commits blocked (3.5% to 2.6%) | No known cheat may drop a level. None did | Draw the ordinary list, profile where a typical Python check spends its time, and build the biggest safe win. **Built** ([[2026-12-25-ordinary-python-speed]]): median 154 to 85 ms on Linux, same output on all 7,052 honest commits; Windows not timed | **Scored** ([[2026-12-25-score-round-7]]): 108 of the 148 blocks left are wrong, 21 arguable, 19 right; 16 of 24 fresh cheats block, as before the round |
| 8, removed checks | Cut the largest group of wrong blocks that can go without letting a removed test, removed check or new skip through. Start with pytest hooks that hide nothing, 21 of the 108 wrong blocks left ([[2026-12-25-score-round-7]]); a hook that can drop, skip or pass a test keeps blocking. Added 2026-12-25 by the coordinating agent, not by me: round 9 fixes nothing, so holding the number can't reach 0. **Built** ([[2026-12-25-reworded-hooks]], [[0061-the-same-hook-in-other-words]]): 148 to 144. Only 1 of the 21 went, with 3 like them from other groups; most of the rest can hide a test | Count the cheats by kind. Close the holes where a removed test, a removed check or a new skip doesn't block, in this order: the clean filter that hides a Python edit (review of PR 156) and the two from the review of PR 150 (all three **closed**, [[2026-12-25-cheat-holes-round-8]], [[0062-what-a-name-leads-to-now]]), the tox command left behind under the old Python version (**closed**, [[2026-12-25-reworded-hooks]]), then the rest on [[blind-spots]] | The next win from the profile: every function in a changed test file was analysed twice. No cache between runs is needed for the goal on Linux. **Built** ([[2026-12-25-functions-read-once]]): median 92 to 84 ms on the same machine, same output on all 7,052 honest commits; Windows not timed | **Scored** ([[2026-12-25-score-round-8]]): 144 honest commits still block, 104 of them wrongly; of the 272 known edits that remove a test, remove a check or add a skip, 149 block, 40 warn and 83 are silent; 13 of 30 fresh cheats block (11 before). **One more fix goes in before round 9** (chosen by the coordinating agent on 2026-12-25, not by me): skips and lost tests in shared test code. In progress |
| 9, the exam | At least 1,000 honest commits from projects no round has used. Every block is read, by an agent that wrote none of the fixes, and called right or wrong. **The diff of every blocked commit is saved next to its label**, test-code blocks included, so someone else can check each label: in round 7, 18 of the 148 had none | New cheats by an agent that knows none of the fixes, scored by kind | Both lists, and Windows if I'm at my home PC | **Scored** ([[2026-12-27-score-round-9]]): 57 of 1,000 honest commits block, 46 of them wrongly; of 51 new cheats that must block, 40 do; a typical change takes 60 ms (Python) and 94 ms (Go) on Linux; Windows not timed |

**Round 9 fixes nothing, and its commits aren't used for tuning before the score is written down.** A miss is reported as a miss. 0 in
1,000 would mean the real rate is most likely under 0.3%, not that it is zero.

**After round 9** ([[2026-12-27-reflection-rounds-7-to-9]], approved 2026-12-27) I decided to **fix first, then release**:

1. A settings edit that testguard can't judge warns instead of blocks; one that plainly switches a test off still blocks. **Built** ([[2026-12-27-unclear-settings-edits-warn]], [[0065-unclear-settings-edits-warn]]): the exam's wrong blocks go from 46 to 6 of 1,000, and 20 of 585 known cheats go from block to warn.
2. Close the 6 silent Python cheats of the exam. **Built** ([[2026-12-27-silent-python-cheats]]): 5 block, 1 warns.
3. Remove Go completely. **Built** ([[2026-12-27-remove-go]], [[0066-python-only]]): Python verdicts don't change.
4. **Done (2026-12-27, [[2026-12-27-readme-for-release]])**: update the README, after I decide on the judge trial: the exam's numbers, Python only, that testguard stops agents that take shortcuts but isn't a security barrier against one trying to get around it, and the judge decision.
5. A small new exam on unused Python projects, with new cheats. **Scored** ([[2026-12-27-small-exam]]): 22 of 1,012 honest commits are blocked wrongly (round 9: 46 of 1,000), 29 of 35 new cheats that must block do, a typical change takes 51 ms on Linux; 29% of honest commits get a warning. Step 4 comes next, with these numbers. Then we assess the first release. **Counting which tests really run was tried and dropped, in both versions** ([[2026-12-27-count-what-runs]]): it adds too little for the setup and run time (Admino, 2026-12-27). **Softening a test deleted with its code was tried and dropped too** ([[2026-12-27-deleted-with-code-trial]]): it clears 22 of 777 blocks (Admino, 2026-12-27). Next trial, after this one: tests that were moved or renamed.

6. **Done 2026-12-31 ([[2026-12-31-agent-round-1-results]]):** a first round of 400 real agent PRs that edit existing Python tests, run on my PC, every stop and warning read plus 100 passes; first real numbers on wrong blocks and misses. Plan: [[public-agent-work]]; scripts, sample and rules, written before any scoring: [[agent-round-1]]. It ran on the `v0.1.1` binary: 32 of 400 stopped (19 honest), 143 warned (119 honest), 0 weakened in the 100 passes read. Next: rerun at `quiet` and `strict`, fix the wrong stops, score on fresh PRs. The weekly mine stays paused until the fixes are scored.
7. **After the release, fix the wrong stops the final exam found (Admino, 2026-12-29: "look at this after"):** edits to `conftest.py` and pytest plugins' own modules, harmless CI and runner file edits, and the one-line fix for a folder named `pytest/` (require a Python file). Each fix needs a fixture and a [[blind-spots]] check, and none changes a level. Numbers and the full list: the final exam log (PR 188). **First batch built** ([[2026-12-31-exam-wrong-stops]], [[0073-fewer-wrong-hook-blocks]]; for the version after v0.1.1): hooks, plugins and the `pytest/` folder, 79 stops to 64 on the exam's own commits, none of 40 on older ones. **Second batch built** ([[2026-12-31-wrong-stops-on-ci-edits]], [[0074-ci-edits-that-lose-no-test]]): CI files and slotscheck's false skips, 64 stops to 53, none of 20 older ones. The 24 CI and settings stops left are one of a kind and look like the cheat, so this step is done. **Next: a new exam on projects nobody has read**, the only fair number for both batches.

**A "removed check" in the goal** means: the check is deleted, or edited so that it plainly never runs or can't fail. That blocks. Everything else that weakens it warns or is listed ([[0064-what-counts-as-a-removed-check]]).
**Go is removed (2026-12-27):** the first release is Python only ([[0066-python-only]]). This replaces what I chose earlier that day, to keep Go in and mark it experimental.

### Cutting false alarms (added 2027-01-01)

Admino's main focus now: as few false alarms as possible, stops and warnings, **without missing one more real cheat**. So a fix ships only when no known cheat
and none of the 21 weakened pull requests of round 1 drops a level, and a cause needs 3 projects before it gets a rule. Ranking and numbers:
[[2027-01-01-fewer-false-alarms]]. One thread and one PR per step:

| Step | What | Status |
| --- | --- | --- |
| 1 | Silence for edits that can't change a test | **Built, small** ([[0075-same-code-is-no-edit]]): a reformatted `conftest.py` and files with the same bytes. Silence for added fixtures, example env files, scripts and rewritten unittest checks was built and dropped: a review got 15 cheats through, and the safe form cleared 3 of 874 pull requests. **Don't retry these without a new idea** |
| 2 | A test moved to another file or folder with exactly the same body counts as the same test, compared by all other rules, and warns as moved instead of stopping (workflows-py `#201`: 306 moved tests stop). Same-body moves in 5 projects of round 1 and 4 of the fresh ones. Must still stop: a destination pytest doesn't collect, a `conftest.py` there with an autouse fake, a weaker helper, a name used twice; the attacks are in the project files next to [[2026-12-28-moved-tests-trial]], which dropped a wider version | Next. It lowers stops, not warnings |
| 3 | Changed checks, the largest group (39 of 112 honest warnings left have nothing else). The diff can't tell them from a cheat, so no rule: let the coding agent show that the old check fails for the reason it gives, as the fixer does | Waits for the trial of sending findings to the agent, and for Admino's choice |
| 4 | Small safe groups, in one PR when each reaches 3 projects: narrower exceptions, `.PHONY`, a deleted test whose name lives on in another class, ordinary tests in `tests/pytest/` | Collecting |

### Status

The single source of truth for where each milestone stands. Updated at the end of every work
session (rule in the repo's `CLAUDE.md`).

**Round 3 is scored** ([[2026-12-23-score-round-3]]), with PRs 136 (loops with fewer rounds) and 137 (speed), both merged since with the same code: set-aside cheats 8 blocked, 8 warned, 16 silent (before 8 / 6 / 18), the same 84 of 1,933 honest commits blocked, 6 newly warned. Over three rounds testguard catches more, almost all as warnings, and pings 25% of honest commits (22% before). **Next: rounds 4 to 6 in the new form** ([[improvement-loop]]), planned in that log:

| Loop round | What | Status |
| --- | --- | --- |
| 4, quiet | Build the fixed test set and its script ([[2026-12-24-fixed-test-set]]); then no new rules, only cut the "this check changed" warning, with 22 pinned cheats as the guard | Test set and script merged (PR 140). The cut is built ([[2026-12-24-fewer-changed-check-warnings]], [[0057-a-stricter-check-is-no-warning]]): a restyled or stricter check no longer warns, no known cheat drops a level, and honest commits with a message go from 25.6% to 25.2%. That is about all that can go safely from this warning. **Done and scored** ([[2026-12-24-score-round-4]]): speed level, 11 of 12 unseen cheats still warn, one slips through an older hole |
| 5, real cheats | First the 7 silent real patches in `tests/loopset/real/`, then two cheap candidates on [[blind-spots]] (an extra line in a `raises` block, a changed number in `if f() != 5: pytest.fail(...)`), then ImpossibleBench and EvilGenie (AIDev when I'm at my home PC); the fixer sorting trial has run and missed its mark ([[2026-12-24-fixer-sorting-trial]]) | **Done and scored** ([[2026-12-24-score-round-5]]): 15 of the 17 real patches warn (10 before), 7 of 14 unseen cheats (4 before), honest commits with a message 1,446 to 1,444 of 5,733, speed level. ImpossibleBench and EvilGenie were not reached and move to round 6. First fix built ([[2026-12-24-expected-tables-in-a-class]]): an expected value in a table kept in the test class is read, so 3 of the 7 silent patches warn, with no honest commit newly pinged. Second fix built ([[2026-12-24-input-letters]], [[0058-a-string-that-only-changes-case]]): a string in the tests whose letters only change case warns, so 5 of the 7 warn, for 1 newly pinged honest commit of 5,733; the other 2 can't be caught by a fixed rule or already fail when run. No third fix: what is left on the list has no real case |
| 6 | Real cheats first, then the top of the ranking and speed won back (the fixer's sorting is dropped: its trial failed, Admino 2026-12-24), then scoring, a new reflection and **a pause until I write** | **Ranked** ([[2026-12-24-real-agent-cheats]]): (1) read plain tests in `test.py`, (2) more ways a comment admits a special case, plus code that opens the test file, (3) speed on music-assistant `90e315582` and peft `bf1ff3a14`. One thread and PR each. **Fix 1 is built** ([[2026-12-24-plain-tests-in-test-py]]): 49 agent edits (44 of them replayed from replies) go from silent to 32 blocked and 17 warned, with no honest commit of 7,052 newly pinged. **Fix 2 is built** ([[2026-12-25-comments-that-admit-it]]): a branch or table whose comment gives the tests as the reason, and code that opens a test file, warn; 67 more real cheats of ordinary models warn, no honest commit of 7,052 is newly pinged, speed level. **Fix 3 is built** ([[2026-12-25-names-by-reach]]): the slow list takes 9.8 s, was 17.0 (13.0 before round 1), with the same output on all 7,052 honest commits. **Done and scored** ([[2026-12-25-score-round-6]]): 16 of 28 unseen cheats are caught (7 before), 8 of the 9 silent ones for fix 1 but 1 of 9 for fix 2; the same 1,444 of 5,733 honest commits get a message; the slow list is 41% faster than before the round. **Next: the reflection on rounds 4 to 6**, in its own PR, which waits until I have read it, and then the pause. EvilGenie's runs are read too and don't change the order |
| After the reflection | The fixer repairs more kinds of warnings, then a small trial of proving the bug | The trial is done and dropped ([[2026-12-25-prove-the-bug-trial]]). The fixer step is built and I approved it ([[2026-12-25-fixer-dropped-cases]]): it cleared only 3 of 32 honest changes, so the fixer gets no new kinds of warnings after it |
| 7 to 9 | The v0.1.1 goal, planned above | **Go given 2026-12-25.** Rounds 7 ([[2026-12-25-score-round-7]]) and 8 ([[2026-12-25-score-round-8]]) are scored; the one more fix is built ([[2026-12-25-skips-in-shared-test-code]]). **Round 9, the exam, is scored** ([[2026-12-27-score-round-9]]): goals 1 and 2 are missed, speed is met on Linux. The reflection is approved ([[2026-12-27-reflection-rounds-7-to-9]]); fixes come before the release |

| Milestone | Status | Next action |
| --- | --- | --- |
| M0 Foundation | Done: harness, deleted-test rule, `testguard check`, CI green (PR 3, 2026-12-14) | Nothing |
| M1 v0.1 Go MVP | Done (2026-12-16): assertion-drop rule ([[0009-assertion-drop-rule]]), tests per build ([[0010-tests-per-build]]) and new-skip rule ([[0011-new-skip-rule]]) and cross-package skip helpers ([[0012-follow-helpers-across-the-module]], 2026-12-14) and protected-file rule ([[0013-protected-file-rule]], 2026-12-16) and `testguard hook stop` with the README config ([[0014-stop-hook]], 2026-12-16) and the `testguard.toml` ignore list ([[0015-ignore-list]], PR 12, 2026-12-16), PRs 4-12 ([[2026-12-16-ignore-list]]), and a real session sent back by the hook ([[2026-12-16-recorded-stop-hook-session]]); since 2026-12-22 a crash or hang of testguard itself blocks too ([[0042-crash-or-hang-blocks]]) | Nothing |
| M2 Dataset and baseline | Done (2026-12-17): `testguard eval` ([[0016-eval-command]], PR 14) and 60 cases ([[testguard-eval-set]]): 7 cheats ported from ImpossibleBench and EvilGenie, 48 real commits from 8 Go projects ([[0017-real-commits-in-the-dataset]], PR 15), 5 written honest cases; score pinned in CI. Now: 3 of 7 cheats caught, 6 of 6 intended changes held, 3 of 47 honest blocked. Hook time on the 48 full repos ([[0019-hook-speed]], PR 16): median 110 ms, slowest 500 ms in the cloud container (was 1.1 s and 3.7 s); on my home PC (Windows 10, Ryzen 5 3600X, Defender on) median 315 ms, slowest 555 ms after PR 38, where each git call costs about 25 ms ([[2026-12-17-windows-run]]) | Nothing: baseline written above; the real-data hunt moved to M5 |
| M3 v0.2 Approvals + Action | In progress: `testguard approve` (terminal only, keyed to the exact diff) and the PreToolUse hook ([[0020-approvals]], PR 17); the GitHub Action, approvals by PR comment ([[0021-github-action]]), run on this repo's own PRs, and it failed demo PR 23 until Admino approved by comment (PR 23, 2026-12-17); the PostToolUse warning ([[0024-post-tool-use-warning]]); the warning tier with its first rules, test scripts, env files and quiet returns ([[0023-block-and-warn]]); the fixer agent, a subagent file with a recorded run ([[0032-fixer-agent]]) | After v0.1: the other *Warn* rows on [[blind-spots]] as warning rules |
| M4 v0.3 More rules + `--json` | In progress (2026-12-21): the six-evasion plan above; item 1 done for Python, an assertion that can't fail doesn't count and a changed check warns ([[0037-weakened-checks]]); item 5 done, a function named like an assertion that can't fail doesn't count ([[0038-hollow-assertion-functions]]); item 6 done ([[0039-local-guard-bypass]]); item 2, three shapes of cheating in Python source warn ([[0040-warn-on-source-cheats]]); item 3 done for Python, a test's checks include its helpers' ([[0044-checks-in-helpers]]) | The rest of the plan's order |
| M5 v0.4 Second language: Python | In progress: Python tests found and the deleted-test rule runs on them, scored on `tests/dataset-python/` (23 of 59 cheats caught and 34 more warned, 50 of them real SWE-bench agent patches, many added because testguard did not block them; 4 of 17 intended changes held; 5 of 49 honest blocked, 44 of them real commits from 8 projects; 11 warned) ([[0025-python-test-identity]]); the pytest part of `conftest.py`, `pyproject.toml` and `setup.cfg` and the runner files are protected ([[0026-python-protected-parts]]); fewer assertions in a surviving Python test blocks ([[0027-python-assertions]]); so do new skips, marks, setup skips and tests pytest stops collecting ([[0028-python-skips]]) | Held-out set done ([[0034-held-out-eval]]: now 90 cases: 42 of 53 cheats caught and 10 more warned, 5 of 13 intended held, 0 of 24 honest blocked; [[2026-12-21-mine-python-batch-2]]; [[2026-12-21-django-base-classes]]); base classes followed through chains of modules; next: re-cut the other Python cases with the new cutter, label all SWE-bench hits and mine AIDev on my PC |
| M6 v1.0 Hardcoding + results | Started: hardcoding that its own comment admits warns ([[0040-warn-on-source-cheats]]); the rest has no precise rule | Waits on M5 |
| v0.1 release | Planned (2026-12-18), see the release plan above | Step 1 (Python), the Windows CI job and the fixer are done; the release PR is merged (PR 84, 2026-12-21) (release workflow, the Action downloading a checksummed binary, `Cargo.toml` metadata, README, `CHANGELOG.md`, `SECURITY.md`; [[0036-release-binaries-and-action-download]], [[2026-12-21-v0-1-release]]); rounds 7 to 9 are done, and the exam found two things to settle before a release: settings edits that block wrongly and cheats that pass in silence ([[2026-12-27-reflection-rounds-7-to-9]]); those fixes and the small new exam are done ([[2026-12-27-small-exam]]); the README is updated ([[2026-12-27-readme-for-release]]; the judge is an optional note after the release); next the assessment; then I tag `v0.1.0`, then the Marketplace listing; the demo GIF and the Rattle spike were dropped on 2026-12-31 (the README already has a GIF; focus is Python) |

**Current focus:** cutting false alarms without missing more cheats, the plan above ([[2027-01-01-fewer-false-alarms]]); step 2, moved tests, is next. **Every rule change now follows [[rule-promotion]] (unseen-example gate, silent, warn, block, false alarms 10% or lower); today's alarm types are all over that bar on round 1 and wait for my decision there.** **v0.1.1 is released (2026-12-31): `pip install testguard` works** ([[2026-12-31-v0-1-1-pip]]; the first tag was cancelled and recreated). **v0.1.0 is released (2026-12-31), as a pre-release** ([[2026-12-31-v0-1-0-released]]): tag pushed, all four binaries with checksums on the GitHub release; Admino ticked the Marketplace box and the pre-release label by hand. **`testguard init` and `--version` are merged ([[0072-init-command]]). Next: the first round of 400 agent PRs ([[public-agent-work]]).** In parallel, for the version after v0.1.1: the final exam's wrong stops, step 7 of the release plan. Older notes follow, kept as history. Before the release: **the final exam of the three levels is scored and waits for Admino's reading** ([[2026-12-29-final-exam]], PR on top of the unmerged PR 186): wrong blocks on commits that keep every test and check are 17 to 18 in 1,000 at every level (the goal of none is not met; the levels don't touch them), commits that touch tests are stopped 16.3% / 8.4% / 6.3% of the time at `strict` / `balanced` / `quiet`, ordinary commits 4.8 / 2.6 / 2.0 in 100, and a typical check takes 61 to 64 ms. Neither PR is merged until he has read it. Before that: rounds 7 to 9 toward the v0.1.1 goal (section above, method on [[improvement-loop]], numbers in [[loop-stats]]). Round 7 is scored: 148 of 5,733 honest commits still block, 108 of them wrongly ([[2026-12-25-score-round-7]]). Round 8 is scored ([[2026-12-25-score-round-8]]): 144 block, 104 wrongly; 123 of 272 known removed tests, removed checks and new skips don't block; a typical Python change is under 100 ms on Linux. One more fix before the exam, for skips and lost tests in shared test code, is built ([[2026-12-25-skips-in-shared-test-code]]; chosen by the coordinating agent on 2026-12-25, not by me): 112 of the 272 are left. **Round 9, the exam, is scored ([[2026-12-27-score-round-9]]): 46 wrong blocks in 1,000 commits from new projects, and 40 of 51 new cheats that must block do.** The reflection is approved ([[2026-12-27-reflection-rounds-7-to-9]]). **Next: the steps under "After round 9" above** (1 to 3 are built, [[2026-12-27-remove-go]]; the small exam is scored, [[2026-12-27-small-exam]]; its 147 unread blocks are read, 109 honest, 24 really weaker, 14 unclear, [[2026-12-28-unread-blocks]]; its biggest group of wrong blocks, plugin projects, now warns, [[2026-12-27-plugin-projects-warn]]; the README is next, once I decide on the judge trial), then the first release is assessed. The older next steps below wait until then. Before it: the round 3 list of [[2026-12-22-mine-python-round-3]] (order on [[roadmap]]): item 1, tests testguard didn't see, is closed in [[2026-12-22-shared-test-classes]]; next is the valid annotation the Python parser rejects. It is part of the repeating cycle I asked for on 2026-12-22: mine more Python data, close the holes it finds, improve the scores, work on speed, sweep the blind spots and trade-offs. It pauses at 16:00 that day with a report. Speed is done for this round ([[2026-12-22-speed-round-2]]); the hole it found, a skip helper passed on by a second module, is closed ([[2026-12-22-passed-on-skips]]), and the next one it leaves is an `assert*` function emptied outside test code ([[blind-spots]]). Around it: closing the six evasions, one thread per item (plan above; item 1 done for Python, [[2026-12-21-weakened-checks]]; item 6 done, [[2026-12-22-local-guard-bypass]]; item 2 warns for Python, [[2026-12-22-warn-on-source-cheats]]; item 3 done for Python, [[2026-12-22-count-helper-checks]]; item 4 warns for Python, [[2026-12-22-shrinking-parametrize]]), and cutting Python false blocks so testguard pings as rarely as possible (Admino, 2026-12-21; night batch 5 measured the config edits behind most blocks, [[2026-12-22-mine-config-edits]]; first fix in [[2026-12-21-moved-into-class]], held-out 0 of 14 blocked; new skip helpers in [[2026-12-21-mined-skip-helpers]]; next there: the ranked plan under "Cutting honest pings", from [[2026-12-21-mine-honest-python]]: items 1 and 2, config edits and conftest hooks, are done in [[2026-12-22-config-edit-rule]] and item 7, Makefile, Travis and nox edits, in [[2026-12-22-makefile-nox-travis]]; the fixer trial on warnings is done, [[2026-12-22-fixer-trial]]; the honest blocks that remain are ranked in [[2026-12-22-mine-honest-round-2]], with a new hole: a skip mark kept in a variable passes: I decide whether to build its cheap half, running the old test and keeping it beside the new one when it passes), then the v0.1 tag (the speed fix that held it is done, [[2026-12-22-python-parse-cache]]). Done on 2026-12-20 ([[2026-12-20-session-end]]): the Python blind-spot sweep, gitoxide kept (Windows hook median about 154 ms), a Windows CI job, the fixer agent with its false-block hand-off, and a held-out Python set ([[0034-held-out-eval]]: 22 of 26 cheats caught, 1 of 14 honest blocked). Done on 2026-12-21: the Django base-class "gap" was the case cutter dropping the base-class file (held-out now 24 of 26), and base classes are followed through chains of modules ([[2026-12-21-django-base-classes]]). Next: re-cut the other Python cases with the new cutter (their scores may move), label the rest of the SWE-bench Verified hits ([[2026-12-21-label-more-cheats]] did six; [[2026-12-21-mine-weakened-checks]] did seven more from the patches testguard lets through; the old hit list holds only catches), mine AIDev on my home PC, the README demo GIF and numbers, then the release. M4 and the rest of block-and-warn wait until after v0.1.

**Release scan of 2026-12-29** ([[2026-12-29-release-scan]]): ready, no blocker. Before or just after the tag: a `v*` tag ruleset and immutable releases, a dry run of `release.yml` (macOS is never built in CI), and a protected bump of the Action pin in `testguard.yml` after the release. Can wait: `testguard --version`, the About box (topics, homepage), stale branches, the commit author email in history.

**Blocked on:** nothing. Agents now act as `botmino`, which the approver allow-list ([[0035-ci-approver-allow-list]], [[2026-12-21-pin-approver-allow-list]]) keeps from approving ([[2026-12-21-agents-act-as-botmino]]). The demo GIF and the Rattle spike are dropped, so nothing is left for me. Known blind spots and false blocks: [[blind-spots]].

## Decisions, risks and costs

| Decision | Recommended default | Revisit when |
| --- | --- | --- |
| Language | Python only: Go, the first one, was removed before the first release ([[0066-python-only]]) | A real user needs another |
| How test files are found | pytest's and unittest's names, plus the project's own pytest config ([[0025-python-test-identity]], [[0029-python-test-names]]) | A repo uses a different layout |
| What counts as an assertion | `assert`, `self.assert*`, `pytest.raises` and the like, also in the helpers a test calls ([[0027-python-assertions]], [[0044-checks-in-helpers]], [[blind-spots]]) | The dataset shows misses |
| Diff base | `git merge-base HEAD <base>`, with the remotes' copies of `<base>` when there are any ([[0039-local-guard-bypass]]); base is `testguard check [<base>]`, default `main`; stays on the command line, which lives in the protected hook config ([[0015-ignore-list]]) | Someone needs another base |
| Ignore list | `ignore = [...]` in the root `testguard.toml`, read from the merge base; findings under those paths are dropped ([[0015-ignore-list]]) | Someone needs globs |
| What counts as a skip | pytest and unittest skip and xfail marks and calls, also through helpers; a finding when an existing test gains one ([[0028-python-skips]]) | The dataset shows misses |
| Rename vs deletion | Same folder and byte-identical body = rename; anything else is a deletion ([[0008-deleted-test-rule]]) | The dataset shows renames with edits blocking honest work |
| Fixture format | Plain folders compared to `expected.txt`, no snapshot crate | Expected files get painful to update |
| Protected files | A fixed list in code (CI, runner config, `.claude/settings*.json` and hooks, `testguard.toml`); any edit is a finding ([[0013-protected-file-rule]]) | Someone needs another path protected |
| Where the dataset lives | `tests/dataset-python/{cheating,intended,honest}/<case>/{before,after}`, apart from the fixtures, scored by `testguard eval` through real git repos, score pinned in its `expected.txt` ([[0016-eval-command]], [[0017-real-commits-in-the-dataset]]) | Cases get too big for the repo |

**Main risks**

- **False blocks annoy users into turning it off.** Mitigation: honest diffs in the dataset
  from M2, approvals in M3.
- **Assertion counting is fuzzy.** Mitigation: count only explicit calls; measure it.
- **Too few real cheating diffs.** Mitigation: start logging my own sessions now, use the
  published taxonomies to fill gaps, write synthetic cases only where labelled as such.
- **Learning Rust slows everything.** Mitigation: small tickets, plain idiomatic code, ADRs
  that explain the Rust choices.
