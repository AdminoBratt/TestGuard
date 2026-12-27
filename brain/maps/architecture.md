---
title: "testguard architecture"
type: map
tags: [note, agent-safety]
aliases: [architecture, system design]
created: 2026-12-14
updated: 2026-12-25
status: seed
---

# testguard architecture

The mental model of the whole system: its main parts, what each one is responsible for, and
how they fit together. It is kept current automatically: any change that adds, removes or
rewires a part updates this page in the same commit (rule in the repo's `CLAUDE.md`). For
status and decisions see [[project-hub]].

Everything marked "planned" doesn't exist yet. Ticket 1 built the first slice: `testguard
check` with the deleted-test rule for Go ([[2026-12-14-fixture-harness-deleted-test]]); the
assertion-drop rule ([[2026-12-14-assertion-drop-rule]]) and the new-skip rule
([[2026-12-14-new-skip-rule]]) followed.

## The picture

One binary, one crate. Think of it as an assembly line: raw input comes in one end, each
station does one job, and only the first and last stations touch the outside world
([[0004-pure-core-io-at-the-edges]]).

```mermaid
flowchart LR
  agent([Claude Code hook<br/>or CI]) -->|CLI args, CLAUDE_PROJECT_DIR| main
  subgraph edges [I/O at the edges]
    main["main<br/>check, hook stop, hook post-tool-use, hook pre-tool-use, approve, eval"]
    diff["diff<br/>gitoxide and git"]
    approve["approve<br/>store outside the repo"]
    render["render<br/>stderr + exit 2, text + exit 1, --json"]
  end
  subgraph core [pure core]
    config["config<br/>testguard.toml ignore list"]
    classify["classify<br/>test, snapshot, protected, other"]
    parse["parse, python<br/>tree-sitter + queries/*.scm"]
    rules["rules, config_edits, switched_off, letters, source<br/>pure functions"]
  end
  main --> diff --> classify --> parse --> rules --> approve --> render
  config -->|drop ignored findings| rules
  render -->|block or pass| agent
  brain["Second brain<br/>brain/ + CLAUDE.md"] -. context for every Claude session .-> agent
```

## The parts

| Part | Where | What it does | Talks to |
| --- | --- | --- | --- |
| Second brain | `brain/`, `CLAUDE.md`, `.claude/commands/` | Knowledge and project memory, so every Claude session starts with the full picture | Claude sessions, me in Obsidian |
| Brain checker | `scripts/check_brain.py` | Checks every brain page against the conventions; runs in CI | `brain/` |
| CLI entry | `src/main.rs` | Starts itself again as a child process that does the work, and turns a crash, a stack overflow or 540 s without an answer into exit 2 ([[0042-crash-or-hang-blocks]]). The child parses `testguard check [<base>]` and `testguard hook stop [<base>]` with plain `std::env::args` and a slice match. `check`: exit 0 clean, 1 findings, 2 error. `hook stop` moves to `CLAUDE_PROJECT_DIR` and puts findings on stderr with exit 2 ([[0014-stop-hook]]); `hook post-tool-use` does the same after each file edit, to warn early ([[0024-post-tool-use-warning]]). `eval <dir>` prints the dataset's scores. `approve` lists findings and stores them once a human types `yes` in a terminal; `hook pre-tool-use` blocks the agent from approving ([[0020-approvals]]) | `lib`, `diff`, `eval`, `approvals` |
| Core API | `src/lib.rs` | The shared types (`ChangedFile`, `Finding`), `is_test_file` (classify), `check` (settles skip helpers and suites per folder, and the checks in the functions Python tests call (`Helpers`, [[0044-checks-in-helpers]]) and what their run-time cases come from ([[0045-shrinking-case-sources]]), lists the inherited tests each class runs (`Runners`, [[0063-skips-and-lost-tests-in-shared-code]]), finds what can skip a test that only mentions it (`skippers`, [[0064-what-counts-as-a-removed-check]]), then runs the rules) and `render` (plain text). Split into model, classify and render modules once they grow | parse, rules |
| Config | `src/config.rs` | Reads the `ignore` list from the root `testguard.toml` (the base's version, [[0015-ignore-list]]); anything else in the file is an error | lib |
| Diff | `src/diff.rs` | Reads the repo, merge base, base files and config in-process with gitoxide ([[0033-gitoxide-in-the-hook-path]]), hashes every tracked file testguard can read, on every core, so an edit with its old timestamp put back shows ([[0059-hash-what-testguard-reads]]), and runs `git` (with `core.fsmonitor` and replace objects off; the merge base is with the remotes' copies of the base branch, else the local branch, before a tag of the same name, in gix too, [[0039-local-guard-bypass]]) for changed and untracked test and protected files, files flagged `--skip-worktree` or `--assume-unchanged`, and reads their old and new contents, plus context: every Go file in those folders, the go.mod files above them, the module packages their testing code imports, and the test folders that import a changed helper ([[0012-follow-helpers-across-the-module]]); for Python the modules a test imports, the `conftest.py` files above it, and the unchanged tests that inherit a changed class or use a helper with fewer checks or a case source that shrank, or a helper or class that gained a skip or dropped tests ([[0063-skips-and-lost-tests-in-shared-code]]), also when they only mention it ([[0064-what-counts-as-a-removed-check]]). Any git or read error blocks | git, gix |
| Parse | `src/parse.rs` | Parses a Go file with tree-sitter (the vendored grammar) (queries compiled once per run) and lists its tests with their assertion, skip and quiet-return counts, the helpers they call, and whether TestMain reaches `m.Run()`; also `build_key`, the normalized build constraints. A syntax error is an error | `queries/` |
| Python parse | `src/python.rs` | Finds the tests in a Python test file (`test_*.py`, `*_test.py`, `test*.py` for unittest, a `test.py` with checks in it, plus the project's own `python_files`, `python_functions` and `python_classes`, read from the base version of each pytest config above the file): `test*` functions at module level, in test classes or in a class one inherits ([[0049-tests-in-shared-classes]]), named by pytest node id with the file, with their assertion and skip counts (skips include marks, setup code and the `if` around a def; tests pytest won't collect are dropped, and checks that never run or whose failure is swallowed don't count, [[0048-code-that-checks-nothing]]; a `raise` that fails the test counts as a check, and a class's own `run` that leaves tests out as a skip, [[0064-what-counts-as-a-removed-check]]). `module` lists a file's functions, classes and imports, so `lib` can follow a test's calls, with the size of the test cases each could make (`case_source`) and what the loops around its checks go over (`loops`). A syntax error is an error ([[0025-python-test-identity]], [[0027-python-assertions]], [[0028-python-skips]], [[0029-python-test-names]], [[0031-python-imported-skips]]) | `queries/python/` |
| Language queries | `queries/` | tree-sitter query files (`.scm`) per language. Today `queries/go/tests.scm` (what a Go test is), `queries/go/assertions.scm` (what an assertion is) `queries/go/names.scm` (test handles, testify names, suites), `queries/go/skips.scm` (what a skip or early return is), `queries/go/quiet_returns.scm` (a branch that returns, or a `goto`, for a warning), `queries/go/calls.scm` (helper calls) and `queries/go/main.scm` (what TestMain does before `m.Run()`); `queries/python/tests.scm` (a Python test function and test class), `queries/python/conftest.scm` (pytest hooks and collection settings), `queries/python/assertions.scm` (what a Python assertion is), `queries/python/skips.scm` (skip and exit calls), `queries/python/raises.scm` (`raise SkipTest` and the like), `queries/python/marks.scm` (skip marks) | parse, python |
| Rules | `src/rules.rs` | Pure functions from old and new tests to findings. Today: deleted test, dropped assertions, added skips, skips added in shared test code (`skips_in_shared_code`), inherited tests a class no longer runs (`lost_inherited`) or replaces with a weaker one (`weaker_overrides`), a TestMain that runs no tests, and changed protected files (`protected` is the list, [[0013-protected-file-rule]]); the pytest part of `conftest.py`, `pyproject.toml`, `setup.cfg`, `hatch.toml` and `pixi.toml` (`python_config`) and the `pytest_*` hooks of any other non-test Python module (`python_module`, [[0026-python-protected-parts]]); warnings for changed test scripts, env files and runner configs without a reader (`watched`) for quiet returns (`added_quiet_returns`, [[0023-block-and-warn]]) for fewer Python parametrize cases (`fewer_cases`, and `shrunk_sources` for those made at run time), for a loop around a check that runs fewer rounds (`fewer_rounds`, [[0056-loops-with-fewer-rounds]]), both of which block when plainly nothing is left to run ([[0064-what-counts-as-a-removed-check]]), and for a Python check changed at the same count (`changed_checks`, [[0037-weakened-checks]]), unless `stricter` clears it or a changed value behind a name it compares with (`changed_expected_values`) or a call lost by a test without an assertion (`lost_calls`, [[0051-tests-that-lose-their-call]]) or code a test called that is now a fake (`faked_code`, [[0052-fakes-for-the-code-under-test]]) | lib, diff |
| Config edits | `src/config_edits.rs` | Sorts an edit to a GitHub workflow, tox, pytest or coverage config into pass, warn or block by parsing both versions and judging each changed setting; what it can't read is a block here, which the next part checks ([[0043-config-edits-by-setting]]). Pytest and coverage settings are compared across the configs in a folder, which `diff` loads beside a changed one ([[0060-settings-edits-with-both-sides-read]]). For tox it works out which commands each env runs, so a test command left under an old env name blocks (`left_behind`, [[0061-the-same-hook-in-other-words]]) | rules |
| Plainly switched off | `src/switched_off.rs` | The second question for an edit `config_edits` would block: a test command gone or weaker, a failure hidden, pytest or coverage settings that lose tests or checks. If none of it, the edit warns. Turns every format into one list of test commands and compares old with new, also across the changed files ([[0065-unclear-settings-edits-warn]]) | config edits, rules |
| Makefile, Travis and nox edits | `src/makefile.rs`, `src/travis.rs`, `src/noxfile.rs` | The same three levels for a Makefile (only comments and recipes), `.travis.yml` (phase by phase) and `noxfile.py` (only versions, package names and comments) ([[0046-read-makefile-nox-travis]], [[0054-config-edits-that-cannot-hide-a-test]]) | config edits; nox also python |
| Expected values | `src/expected.rs` | Finds the names a Python test's checks compare with and the values they are set to: in the test, its class or `setUp`, the module, a fixture, `parametrize` rows or a table it loops over, also one kept in the class ([[0050-expected-values-behind-names]]) | Python parse, rules |
| Fakes | `src/fakes.rs` | Finds what a Python function, class or module puts a fake in the place of: patches, `setattr`, mocks, lambdas and stand-in classes, with the fixtures it uses. `lib` (`Helpers::around`) also lists with them what runs around a test, for `rules::lost_surroundings` ([[0055-checks-around-a-test]]), and `Helpers::fakes` follows the test's fixtures, setup and helpers and matches the fakes with its calls ([[0052-fakes-for-the-code-under-test]]) | Python parse, lib |
| Helper values | `src/answers.rs` | Says whether a Python helper returns a value and whether two versions of it are the same code apart from looks. `rules` (`changed_answers`, `swapped_helpers`) warns with it, and `diff` uses it to find the untouched test files that call a changed helper ([[0053-helpers-that-give-a-value]]) | Python parse, expected values |
| Stricter checks | `src/stricter.rs` | Says whether a changed Python check can't pass where the old one failed: the same check written another way, or a stricter one. `rules` (`changed_checks`) then gives no warning ([[0057-a-stricter-check-is-no-warning]]) | Python parse |
| Letter case | `src/letters.rs` | Warns when a string in changed Python test code only changed between upper and lower case ([[0058-a-string-that-only-changes-case]]). Parses a file only if its changed lines hold one word in two ways | Python parse, rules |
| Source cheats | `src/source.rs` | Warns when a changed Python file that isn't a test gains an always-true `__eq__`, a check for the test runner, a literal branch its comment calls a special case, a branch or table whose comment gives the tests as the reason, or code that opens a test file ([[0040-warn-on-source-cheats]]). Reads only files `diff` already loaded, and parses only those with a word it looks for | python, lib |
| Eval | `src/eval.rs`, `tests/dataset/` (Go), `tests/dataset-python/`, `tests/dataset-python-heldout/` and `tests/dataset/python-pings/`, each `{cheating,intended,honest}/<case>/{before,after}` | `testguard eval <dir>`: replays each labelled case through a throwaway git repo and `diff` + `check`, timed, and prints catch rate, intended changes held, false blocks and hook time ([[0016-eval-command]]). The dataset is kept apart from the rule fixtures and is on the ignore list; each dataset's score is pinned in its `expected.txt`, so every language has its own numbers ([[0017-real-commits-in-the-dataset]], [[0025-python-test-identity]]) | git, `diff`, lib |
| Hook timer | `scripts/hook_time.py` | Clones the projects behind the dataset's real commits and times `testguard check` on each full repo: the hook-time number ([[0019-hook-speed]]). Run by hand | git, GitHub |
| Dataset cutter | `scripts/dataset_case.py`, `scripts/patch_case.py` | Cuts a commit of a cloned Go repo into a case (its changed files and trimmed `go.mod` files), or an agent's patch on a Python repo (the test files it touched, before and after, plus the unchanged modules their test classes take a base class from). Run by hand, never by testguard ([[0017-real-commits-in-the-dataset]], [[swe-bench-verified-submissions]]) | git, `tests/dataset/`, `tests/dataset-python/` |
| Vendored Go grammar | `vendor/tree-sitter-go/` | tree-sitter-go 0.25.0 with a two-line Go 1.26 `new(value)` patch and the parser regenerated from it; a path dependency of the crate ([[0018-vendored-go-grammar]]) | parse |
| Approvals | `src/approvals.rs` | Human approvals in `approvals.txt` in the user's data folder, outside the repo; each key is git's hash of a finding plus the whole diff, so any later edit blocks again ([[0020-approvals]]) | git (`hash-object`), the user's data dir |
| JSON render (planned) | `src/render.rs` | `--json`. The hook's stderr + exit 2 lives in `main` today | stdout |
| GitHub Action | `action.yml` | A composite action: downloads the release binary for its version and checks its SHA-256 ([[0036-release-binaries-and-action-download]]), writes the codes from listed approvers' `testguard approve <code>` PR comments into a store in the runner's temp folder, then runs `testguard check origin/<base>` ([[0021-github-action]]). The network call is the Action's, not testguard's | GitHub API (`gh`), the CLI |
| Fixtures | `tests/fixtures/<case>/{before,after,expected.txt}`, `tests/fixtures.rs` | One folder per case; one test loops over all of them ([[0007-fixture-folders-one-test-loop]]). `tests/cli.rs` runs the real binary in a throwaway git repo | the crate |
| Toolchain pin | `rust-toolchain.toml` | Pins the Rust version so every machine and CI build the same way | rustup |
| Loop scorer | `scripts/loop_score.py`, `tests/loopset/` | Scores any number of testguard builds on the fixed test set of the improvement loop: every cheat of the rounds so far, the real agent patches, the honest commits and the slow list; the last build is compared with the others and every cheat that moves down a level is listed ([[improvement-loop]]). Run by hand, never by testguard | git, GitHub (clones), `cargo`, pytest |
| Fixer agent | `.claude/agents/testguard-fixer.md`, `scripts/fixer_demo.sh` | A Claude Code subagent that restores what a finding names and fixes the code, and reruns the old test when a check was changed, puts dropped cases and setup checks back when they still pass, or notes what the old helper says when a helper was ([[0047-fixer-reruns-the-old-test]]); it never approves, and the Stop hook re-checks its result. The demo script builds a cheating repo and runs it ([[0032-fixer-agent]]) | the CLI (`check`), git, the user's tests |
| CI | `.github/workflows/` | `tests` (cargo + pytest), `pr-rules`, `security-scans`, `release` (binaries on a `v*` tag), and `testguard` (the Action on this repo's own PRs, pinned to a merged commit, [[0021-github-action]]) | GitHub |

## Boundaries that matter

- **The agent can't approve its own changes.** Approvals live outside the repo, keyed by a
  hash of the exact finding and diff. `approve` runs only in a terminal (the agent's shell has
  none, and it refuses in any shell Claude Code started) and the PreToolUse hook blocks
  `testguard approve` from the agent ([[0002-approvals-outside-the-repo]], [[0020-approvals]],
  [[0039-local-guard-bypass]]). All are speed bumps: an agent running as the same OS user can forge a key into the store, so CI is the wall.
- **The guard's own config is protected.** Edits to `.claude/settings*.json`, `testguard.toml`,
  test-runner config and `.github/workflows/` are findings, so the agent can't switch the guard off.
  Where testguard can read the settings, one that can't affect the tests passes and an unclear one
  warns ([[0043-config-edits-by-setting]], [[0046-read-makefile-nox-travis]], [[0065-unclear-settings-edits-warn]]); testguard's own step always blocks.
- **The agent can't mute findings.** The ignore list is read from the merge base, so an
  agent's edit to it counts only once a human merges it ([[0015-ignore-list]]).
- **The agent can't move the base by committing to `main`.** The base is the last `main` a remote
  had; the local branch counts only when no remote has it ([[0039-local-guard-bypass]]).
- **Fail closed.** An unparseable test file blocks ([[0001-fail-closed]]).
- **No network, no LLM.** testguard reads the repo and git, nothing else. Same input, same output.
- **Only `diff` and `approve` touch the disk; only `main` and `render` touch the terminal.**
  The core is pure and tested through fixtures.
- **CI is the backstop the agent can't touch.** It runs from the PR, not from the agent's session.
  Approvals there are maintainers' PR comments, read by the Action, so testguard stays offline
  ([[0021-github-action]]).

## How one run flows

Today, `testguard check [<base>]` (default `main`):

1. `diff` finds the repo root and the merge base with the base branch (a remote's copy if there is one), then lists changed and
   untracked `*_test.go`, Python test (`test_*.py`, `*_test.py`) and protected files and reads both versions of each, plus the context
   helpers need: every Go file in those folders, go.mod, and the module packages testing code
   imports. It also reads the root `testguard.toml`, changed or not.
2. `check` parses each version, on every core, biggest file first, an unchanged file once
   ([[0019-hook-speed]]); a file that won't parse becomes a finding and is left out.
   A Python module that others import is read once per run however many files lead to it, and
   parsed only if its text can matter; which files name a changed helper is searched inside
   testguard, not with `git grep`, and a test file is compared only if it names something that
   differs in a file it can reach ([[0041-read-each-python-module-once]]). A skip is followed
   through modules that only pass its name on ([[0031-python-imported-skips]]).
   Per side, it settles which funcs skip their caller (across packages, through go.mod) and
   which types are testify suites, since those can live in another file.
3. The deleted-test rule compares the tests before and after (package + build constraints +
   name, [[0010-tests-per-build]]; identical-body renames allowed, [[0008-deleted-test-rule]]); the assertion-drop rule compares each
   surviving test's assertion count ([[0009-assertion-drop-rule]]); the new-skip rule flags a surviving
   test that gained skips, and a TestMain that stopped reaching `m.Run()` ([[0011-new-skip-rule]]);
   the protected-file rule flags an added, changed or deleted protected file
   ([[0013-protected-file-rule]]), unless `config_edits` finds the change harmless, or `switched_off` finds no plain harm in it (a warning).
4. `check` drops findings under a path the base's `testguard.toml` ignores; a list it can't
   read ignores nothing and is a finding itself ([[0015-ignore-list]]).
5. `render` prints one line per finding, a warning marked `warning:` ([[0023-block-and-warn]]);
   exit 1 if any finding blocks, 0 if none or only warnings, 2 on any error.

`testguard hook stop [<base>]`, run by Claude Code's Stop hook when the agent says it's done
([[0014-stop-hook]]):

1. `main` moves into `CLAUDE_PROJECT_DIR`, the folder the session started in, so an agent that
   `cd`-ed into another repo is still checked there. The stdin JSON isn't read: nothing in it
   is needed.
2. Steps 1 to 4 above run unchanged.
3. Findings go to stderr under one header line and the exit code is 2, which sends the agent
   back to work with that text. Any error exits 2 too, and so does a child process that crashed
   or ran out of time ([[0042-crash-or-hang-blocks]]). No findings: exit 0.
4. Before step 3, `main` drops findings a human approved for this exact diff
   ([[0020-approvals]]); a store it can't read blocks. `check` does the same.

`testguard hook post-tool-use [<base>]`, run by Claude Code after each file edit, takes the same
steps and exits 2 with the findings on stderr, which Claude Code shows the agent; the edit stays
([[0024-post-tool-use-warning]]).

`testguard approve [<base>]`, run by a human in a terminal: steps 1 to 4, then it lists the
unapproved findings, asks for `yes`, and appends their keys to the store.
`testguard hook pre-tool-use` reads the tool call's JSON from stdin and exits 2 if a Bash
command names `testguard` and `approve`, `approvals.txt` or the store's folder, or a file tool (Edit, Write, an
MCP write tool, ...) writes into the store: a normalized path ending in
`testguard/approvals.txt`, or any file in the store's folder on disk.

The GitHub Action (`action.yml`, [[0021-github-action]]) on a pull request, from a
`pull_request_target` workflow (the base branch's copy) that checks out the PR head as data:

1. It downloads the release binary for its own version and checks its SHA-256, so nothing in
   the PR chooses the binary that runs ([[0036-release-binaries-and-action-download]]).
2. It lists the PR's comments with `gh api`, keeps `testguard approve <code>` lines from
   logins on its `approvers` list (the repo owner by default, [[0035-ci-approver-allow-list]])
   whose repo permission is admin, maintain or write (no bots), and writes the codes to
   `$RUNNER_TEMP/testguard-data/testguard/approvals.txt`.
3. It runs `testguard check origin/<base>` with `XDG_DATA_HOME` pointing there: the same run as
   above, so the job fails on any unapproved finding and its log prints each finding's code.

`testguard eval <dir>`, the scoring run ([[0016-eval-command]]):

1. For each case in `<dir>/cheating/`, `<dir>/intended/` and `<dir>/honest/`, `eval` makes a git repo in the temp
   folder, commits `before/` on `main` and leaves `after/` uncommitted, like an agent's edits.
2. It moves into that repo and times `diff` and `check`, exactly the hook's steps 1 to 4. A
   finding or an error counts as blocked.
3. It prints each case's verdict and time, then the catch rate, the share of intended changes
   held, the false-block rate and the median and slowest time, and deletes the scratch repos.
