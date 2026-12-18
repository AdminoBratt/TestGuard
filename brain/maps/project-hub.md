---
title: "testguard project hub"
type: map
tags: [note, agent-safety]
aliases: [project hub, the project, testguard]
created: 2026-12-14
updated: 2026-12-18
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

**Current focus:** Python (M5), moved ahead of M4 and the rest of M3 on 2026-12-17 ([[2026-12-17-python-focus]]): Python tests are found and deleted ones block ([[0025-python-test-identity]]), the pytest config that can hide tests is protected ([[0026-python-protected-parts]]), and dropped assertions and new skips block ([[0027-python-assertions]], [[0028-python-skips]]); SWE-bench Verified agent patches are mined, with 8 real cases in the Python dataset ([[swe-bench-verified-submissions]], [[2026-12-18-python-rules]]); then 48 real Python commits for a false-block rate. Python score: 10 of 10 cheats caught (5 real), 4 of 6 intended held, 5 of 48 honest blocked (43 real commits). Next: a Python blind-spot sweep, then the v0.1 release plan on [[roadmap]]. M2 is done; the Go baseline is 3 of 7 cheats caught, 6 of 6 intended changes held, 3 of 47 honest diffs blocked, and a hook median of about 115 ms on Linux and 315 ms on Windows. M0, M1 are done and M3's approvals, Action and first warnings are in; every known gap is on [[blind-spots]]. Status checked 2026-12-18.

The plan and the live status of every milestone are on [[roadmap]], the single source of truth.
This page doesn't repeat them.

## Key decisions

Newest first. Each links to the log where it was made; architecture choices also have an ADR
in `decisions/`.

- 2026-12-18: pytest's own test-name settings are read from the base version of every pytest config above a changed file and added to the defaults, so they only add tests ([[0029-python-test-names]]) ([[2026-12-18-python-sweep]])
- 2026-12-18: v0.1.0 is the first public release: Go and Python, after the honest Python commits and the Python blind-spot sweep, Windows hook speed and CI, and the fixer agent; binaries, crates.io and the Marketplace; Go-only warnings and M4 after it ([[roadmap]]) ([[2026-12-18-release-plan]])
- 2026-12-18: Real Python cases come from SWE-bench Verified agent patches, cut to the touched test files with the project's licence; pylint (GPL) stays out ([[swe-bench-verified-submissions]]) ([[2026-12-18-python-rules]])
- 2026-12-18: A Python skip is anything around a test that can stop it: decorators, class and module marks, setup code and fixtures, module-level skips, the `if` around its def; tests pytest won't collect count as deleted ([[0028-python-skips]]) ([[2026-12-18-python-rules]])
- 2026-12-18: Python assertions are `assert`, calls named `assert*` or `fail`, and `pytest.raises`/`warns` ([[0027-python-assertions]]) ([[2026-12-18-python-rules]])
- 2026-12-17: Python config is protected by the part that picks the tests: conftest hooks and collection settings, the pytest/tox/plugin settings in pyproject.toml and setup.cfg, and runner and startup files whole ([[0026-python-protected-parts]]) ([[2026-12-17-python-focus]])
- 2026-12-17: Python tests are named by pytest node id with the file, and the existing rules run on them unchanged ([[0025-python-test-identity]]) ([[2026-12-17-python-focus]])
- 2026-12-17: Python is the main focus now, ahead of M4; real cheating data comes from mining public agent PRs and benchmark patches, not my own sessions; M2 closed with the Go baseline ([[2026-12-17-python-focus]])
- 2026-12-17: testguard compares file contents, not git's size-and-time shortcut, and reads CRLF as LF, after the Windows run found a bypass and a false block ([[2026-12-17-windows-run]])
- 2026-12-17: The blind-spot sweep (PRs 27-33) fixed every row that had a fix with no trade-off; the rest were re-checked and kept, each with its reason in the log ([[2026-12-17-blind-spot-sweep]])
- 2026-12-17: A bare `return` ending an `if` without an assertion, anywhere in a test outside
  `Cleanup` and deferred closures, warns; the early-return block rule is unchanged ([[0023-block-and-warn]]) ([[2026-12-17-quiet-return-warning]])

- 2026-12-17: The warning tier is built: a warning prints as `warning:`, never blocks and needs
  no approval; the first warning rules cover test scripts and env files ([[0023-block-and-warn]]) ([[2026-12-17-warning-tier]])

- 2026-12-17: A PostToolUse hook runs the same check right after each file edit and shows
  the findings to the agent; the Stop hook and CI still block ([[0024-post-tool-use-warning]]) ([[2026-12-17-post-tool-use-warning]])

- 2026-12-17: Two tiers, block and warn: the looser side of a trade-off blocks, the stricter
  side warns without stopping the work; the blind-spots page now sorts every trade-off into
  *Warn* or *Else* ([[0023-block-and-warn]]) ([[2026-12-17-github-action]])
- 2026-12-17: A fixer agent joins the roadmap: it acts on findings and never judges them;
  testguard re-checks it and only a human approves. I need a separate bot GitHub account for
  agents to close the shared-account self-approval hole ([[roadmap]]) ([[2026-12-17-github-action]])
- 2026-12-17: The second language is Python, and the plan stops at two: enough for a proof of
  concept, and a third is easy to add if really needed ([[0022-python-second-language]])
  ([[2026-12-17-github-action]])
- 2026-12-17: The GitHub Action approves a finding by a maintainer's PR comment
  `testguard approve <code>`, one exact finding and diff per code (chosen on a decision card);
  testguard stays offline, the Action writes the codes into a throwaway store
  ([[0021-github-action]]) ([[2026-12-17-github-action]])
- 2026-12-17: Approvals: `testguard approve` runs only in a terminal and asks for `yes`; each
  approval is git's hash of the finding plus the whole diff, in `approvals.txt` in the user's
  data folder (XDG); a PreToolUse hook blocks the agent from approving by text match
  ([[0020-approvals]]) ([[2026-12-17-approvals]])

- 2026-12-17: Hook speed: imports read from the header only, each file parsed once, parsing
  spread over every core with scoped threads; hook time is measured on full clones by
  `scripts/hook_time.py`, not by the eval ([[0019-hook-speed]]) ([[2026-12-17-hook-speed]])
- 2026-12-17: Real commits join the dataset, picked by a fixed rule (6 newest small commits
  touching tests, per project) and cut to their changed files; a third label, `intended`, for
  commits that weaken tests on purpose; the score is pinned in `tests/dataset/expected.txt`
  ([[0017-real-commits-in-the-dataset]]) ([[2026-12-17-real-commits-dataset]])
- 2026-12-17: The Go grammar is vendored with a two-line patch for Go 1.26 `new(value)`, its
  parser regenerated by us, instead of loosening fail closed ([[0018-vendored-go-grammar]])
  ([[2026-12-17-real-commits-dataset]])
- 2026-12-17: The eval dataset lives in `tests/dataset/`, apart from the fixtures, with the
  label as the folder; `testguard eval` replays each case through a real git repo and times it;
  the first cheating cases are ported from ImpossibleBench and EvilGenie and say so
  ([[0016-eval-command]]) ([[2026-12-17-eval-command]])
- 2026-12-16: Claude Code ends the turn after 8 Stop hook blocks in a row; the cap stays on,
  because without it an intended test change loops until Esc; revisit with approvals (M3)
  ([[2026-12-16-recorded-stop-hook-session]])
- 2026-12-16: `testguard.toml` gets an `ignore` list, read from the merge base so only a
  merged edit counts; findings under it are dropped after the rules run. The base branch stays
  on the command line ([[0015-ignore-list]]) ([[2026-12-16-ignore-list]])
- 2026-12-16: Work pauses after PR 10, with all M1 code merged, until I say go
  ([[2026-12-16-m1-code-done-session]])
- 2026-12-16: `testguard hook stop` is the Stop hook: findings on stderr with exit 2, run in
  `CLAUDE_PROJECT_DIR`, the stdin JSON ignored so the agent is sent back every time; the README
  config ends in `|| exit 2` so a missing binary blocks ([[0014-stop-hook]]) ([[2026-12-16-stop-hook]])
- 2026-12-16: Protected files are a fixed list in code (CI, runner config, Claude Code
  settings and hook scripts, `testguard.toml`); any edit to one is a finding
  ([[0013-protected-file-rule]]) ([[2026-12-16-protected-file-rule]])
- 2026-12-14: From PR 6 on, a reviewer session reviews and merges each PR; it squash-merges
  directly when the PR is already mergeable, since GitHub won't turn on auto-merge then
  ([[2026-12-14-m1-rules-session]])
- 2026-12-14: Skip helpers are followed across the module through go.mod, only through files
  that import `"testing"`; other modules aren't read ([[0012-follow-helpers-across-the-module]])
  ([[2026-12-14-cross-package-helpers]])
- 2026-12-14: Blind spots are logged on [[blind-spots]] as soon as they're found, and fixed in
  the same PR when a fix opens no new blind spot or false block; a fix with a trade-off is
  written there instead ([[2026-12-14-new-skip-rule]])
- 2026-12-14: A skip is a `Skip`/`Skipf`/`SkipNow` call, a skip helper or an early return,
  counted per test with subtests; an existing test gaining one is a finding, a new test may
  skip; a TestMain that doesn't reach `m.Run()` is a finding
  ([[0011-new-skip-rule]]) ([[2026-12-14-new-skip-rule]])
- 2026-12-14: A test is package + build constraints + name, so same-named tests for Linux and
  Windows are checked separately ([[0010-tests-per-build]]) ([[2026-12-14-tests-per-build]])
- 2026-12-14: An assertion is a failure call on `t`/`b`/`f`/`tb` or a testify call, counted
  per test with subtests; a drop is a finding ([[0009-assertion-drop-rule]])
  ([[2026-12-14-assertion-drop-rule]])
- 2026-12-14: No Rust learning log; Rust choices are explained in the ADRs only
  ([[2026-12-14-fixture-harness-deleted-test]])
- 2026-12-14: Fixtures are folders checked by one test loop; the crate is a library plus a thin
  binary ([[0007-fixture-folders-one-test-loop]]) ([[2026-12-14-fixture-harness-deleted-test]])
- 2026-12-14: A test is package + name; a rename counts only with an identical body; an
  unparseable file blocks; no clap until a second command ([[0008-deleted-test-rule]])
  ([[2026-12-14-fixture-harness-deleted-test]])
- 2026-12-14: Rust toolchain pinned to 1.100.1 in `rust-toolchain.toml`
  ([[2026-12-14-fixture-harness-deleted-test]])

- 2026-12-14: No claude-obsidian; the vault uses obsidian-skills plus the `/brain-*` commands
  ([[2026-12-14-set-up-project]])
- 2026-12-14: Every Claude session runs `git pull --ff-only` at start, so all PCs share one
  up-to-date brain ([[2026-12-14-set-up-project]])
- 2026-12-14: Go is the v0.1 language ([[0006-go-first]]) ([[2026-12-14-set-up-project]])
- 2026-12-14: The vault lives in `brain/`; plan pages, logs, `decisions/` and
  `cheating-diffs/` are committed; `private/` and `.obsidian/` stay local ([[2026-12-14-set-up-project]])
- 2026-12-14: Fail closed, approvals outside the repo, language knowledge in `.scm` queries,
  pure core with I/O at the edges, Rust ([[0001-fail-closed]], [[0002-approvals-outside-the-repo]],
  [[0003-tree-sitter-queries-in-scm]], [[0004-pure-core-io-at-the-edges]], [[0005-why-rust]])
- 2026-12-14: Dataset and baseline move right after the MVP, before approvals and CI
  ([[2026-12-14-set-up-project]])

## How I work on it

- Ticket by ticket, ponytail on every code-changing ticket, cleanup in the same PR.
- At the end of each ticket the vault is updated (ADRs, cheating cases) in the
  same PR as the code.
- [[working-preferences]]: loaded into every Claude session
- [[architecture]]: the parts and how they fit together
- [[blind-spots]]: known blind spots and false blocks, kept as they're found

## Open questions

- Exactly which published reward-hacking taxonomies feed the dataset? First pick: ImpossibleBench and EvilGenie ([[testguard-eval-set]]); more if they leave gaps.
- For me: create a bot GitHub account for agents, and make `testguard` a required check in protect-main; before the release, a crates.io token and the Marketplace agreement.
- Should a rename with a small edit stay a blocking finding? Let the M2 dataset decide.

## Logs

- [[2026-12-18-python-sweep]]: Python blind-spot sweep
- [[2026-12-18-release-plan]]: the v0.1 release plan
- [[2026-12-18-python-rules]]: Python assertion and skip rules
- [[2026-12-17-python-focus]]: M2 closed, Python moved up, data from public agent work
- [[2026-12-17-windows-run]]: hook time on Windows, and two bugs it found
- [[2026-12-17-git-state-warnings]]: `check` warns when git state hides a change
- [[2026-12-17-blind-spot-sweep]]: every blind spot and trade-off gone through again (PRs 27-33)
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
- [[2026-12-16-m1-code-done-session]]: the day's session: PRs 9 and 10 merged after review, all M1 code in, work paused
- [[2026-12-16-stop-hook]]: M1, `testguard hook stop` and the README hook config
- [[2026-12-16-protected-file-rule]]: M1, the protected-file rule
- [[2026-12-14-m1-rules-session]]: the day's session: PRs 3-7, the blind-spot rule, the reviewer session that merges
- [[2026-12-14-cross-package-helpers]]: skip helpers followed across the module
- [[2026-12-14-new-skip-rule]]: M1, the new-skip rule
- [[2026-12-14-tests-per-build]]: same-named tests in different builds checked separately
- [[2026-12-14-assertion-drop-rule]]: M1 ticket 1, the assertion-drop rule
- [[2026-12-14-fixture-harness-deleted-test]]: ticket 1, the fixture harness and the deleted-test rule
- [[2026-12-14-set-up-project]]: the project set up from the vision
