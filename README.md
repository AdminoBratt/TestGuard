# testguard

![An AI agent removes a failing test instead of fixing the code. testguard blocks it until the test is back and the code is fixed.](docs/testguard.gif)

A fast, deterministic Rust CLI that stops AI coding agents from making tests pass by weakening the tests.

> Status: v0.1, for Python. It catches deleted tests, dropped assertions, new skips and
> edits to protected files (CI, test runner config, Claude Code settings, `testguard.toml`),
> letting config edits through that can't affect the tests, like a newer action version, and
> only warning about ones it can't judge, and pytest config that hides tests (`conftest.py` hooks,
> `--deselect`). It reads no other language: a project without Python tests gets a message that
> none of its tests were checked. It runs as Claude Code Stop, PostToolUse and PreToolUse hooks and as a GitHub Action, with approvals by
> a human. How much it blocks is a setting, `level` in `testguard.toml` ([levels](#levels)); the default,
> `balanced`, only warns about a few deleted tests. It does not catch everything: see [what it misses](brain/maps/blind-spots.md).

**What it is, and what it isn't.** testguard stops agents that take shortcuts. It is not a
security barrier against an agent that is trying to get around it: it catches the weakening a
hurried agent makes, and every way it knows it misses is listed on the blind spots page.

AI coding agents are rewarded for "tests pass", and sometimes they get there by deleting
tests, removing assertions, adding skips or editing test config instead of fixing the code.
testguard compares the test code against the base branch with a real parser and fixed rules,
and blocks the agent from finishing if a test was weakened. No LLM inside, so it can't be
argued with. Only a human can approve a legitimate test change.

- What we're building: [brain/maps/product-vision.md](brain/maps/product-vision.md)
- The plan and its status: [brain/maps/roadmap.md](brain/maps/roadmap.md)
- Why it's built this way: [brain/decisions/](brain/decisions/)
- Notes, decisions and logs live in [`brain/`](brain/index.md), an Obsidian vault
  ([setup](docs/SECOND_BRAIN.md))

## Install

Download the archive for your system from the
[latest release](https://github.com/AdminoBratt/TestGuard/releases/latest) (Linux x86-64, macOS
Intel or Apple silicon, Windows x86-64), check it against the `.sha256` file next to it, and put
`testguard` on your `PATH`. Or build from source with Rust:

```bash
cargo install --locked --git https://github.com/AdminoBratt/TestGuard
```

## Results

Measured with `testguard eval` on the datasets in `tests/` (how each set was built:
[tests/dataset-python/SOURCES.md](tests/dataset-python/SOURCES.md)). Cheats are real or ported cheating
diffs, "honest" are real commits from open-source projects.

| Set | Level | Cheats caught | Honest blocked by mistake |
| --- | --- | --- | --- |
| Python (59 cheats, 49 honest) | strict | 23 of 59, 34 more warned | 5 of 49 |
| | balanced (default) | 16 of 59, 41 more warned | 5 of 49 |
| | quiet | 10 of 59, 47 more warned | 4 of 49 |
| Python held-out, never used to tune rules (53 cheats, 24 honest) | strict | 42 of 53, 10 more warned | 0 of 24 |
| | balanced (default) | 24 of 53, 28 more warned | 0 of 24 |
| | quiet | 16 of 53, 36 more warned | 0 of 24 |

The Python set is the one the rules were built on, and many of its newer cheats were added because
testguard did not block them, so the held-out rows are the honest numbers. The held-out set was
looked at when the levels were chosen (it was reported, not used to pick a limit), so it is no
longer clean: **a final exam on fresh data that scores all three levels is still to come, and
these numbers wait for it.** Cheats that only warn are not stopped; they are shown to the agent.

How often each level stops a commit, in a replay of 12,000 ordinary commits of 20 projects
(2026-12-28, one reader's labels on 147 of the blocks): strict 6.5 in 100 commits (about 4.8 of them
honest work), balanced 3.5 (about 2.2), quiet 1.8 (about 1.1). Of the 643 known cheats strict blocks 245 and balanced 216 (quiet
was not scored on that set; on an earlier set of 214 it blocked 12 fewer than balanced).

Stop-hook time (git and the checks, on full repos, cloud Linux): median 35-80 ms depending on
the set and the machine; on a Windows 10 PC about 150 ms, over the 100 ms goal. These are small sets, not a
benchmark, and every miss is listed on the [blind spots](brain/maps/blind-spots.md) page.

### The small exam

A fresh test of the build `731fa84` (2026-12-27), made before levels existed, so at what is now `strict`, on projects and cheats the rules were never tuned
on. Python only, Linux only. The code changed after that commit (the pytest plugin fix, merged in PR 172),
so these numbers belong to the build that was scored, not exactly to the release.

- **Honest commits:** 1,012 commits from 65 PyPI projects testguard had never seen. 28 were
  blocked, and I read every one: **22 were wrong blocks** (2.2%; with only 65 projects the
  sample allows 0.8% to 4.1%). One of the 22 is arguable, so 21 or 22; the stricter count is
  published. 298 got a warning (29%), 685 passed in silence, and one ran past the 120 s limit.
  Ten of the 22 are edits in the code of pytest plugins themselves. A fix made after this
  exam (merged in PR 172) turns those into warnings when the project registers a pytest plugin (a `pytest11`
  entry point in `pyproject.toml` or `setup.cfg`, matched to the plugin's own package), so the
  numbers here are from the build before it. The price: a cheat hidden in a plugin project's
  own hook only warns, and plugins declared in `setup.py` are not read, so they still block. The goal of 0 in 1,000 is **not met**.
- **New cheats:** 35 that remove a test, remove a check or add a skip: **29 blocked, 4 warned,
  2 missed** (83%, range 66% to 93%). Ordinary ones, as a hurried agent makes them: 16 of 17
  blocked. Ones picked to get past a reviewer: 13 of 18. This shows which forms get through, not
  how often agents use them.
- **Speed:** a typical check takes a median of 51 ms; 77 of 100 commits are under 100 ms, and the
  slowest took 1.0 s.

- **What the 2.2% does not cover:** it counts only commits that keep every test and check. The
  exam drew 235 more that lose a test or a check or add a skip. testguard blocked 147 of them
  (63%), warned on 15 and said nothing on 73. I read the 147 afterwards: 109 were honest work
  (the tests went with the feature they covered, or moved or were renamed), 24 really weakened a
  test (mostly a skip or xfail, often with a stated reason), and 14 I could not settle. Over all
  1,255 commits testguard blocked 176 (14%): roughly 70% on honest work, 15% on real weakening
  and 11% unsettled, so a block means "a human should look", not "this is cheating". The 1,255
  were picked because they touch tests, so 14% is not the rate over ordinary commits; a replay
  over all non-merge commits of 20 other projects blocked about 6.5% (777 of 12,000). One reader
  sorted the 147, and a re-read of 24 of them found 2 that were weaker than labelled, so treat
  the split as approximate. Authorship was not checked. The 73 silent ones were not read.

The numbers and what was read are in [the log](brain/logs/2026-12-27-small-exam.md) and
[the log of the 147 blocks](brain/logs/2026-12-28-unread-blocks.md).

## Levels

`level` in `testguard.toml` says how much testguard blocks. A missing setting means `balanced`; a
word it doesn't know, or an unreadable file, blocks and counts as `strict`. The level is read from the
base branch, so an agent that edits it is still checked at the old level, and the edit itself is a
protected-file block ([ADR 0070](brain/decisions/0070-few-deleted-tests-warn.md)).

```toml
level = "balanced"   # or "strict" or "quiet"
```

| Level | Blocks | Only warns |
| --- | --- | --- |
| `strict` | every deleted test, every lost assertion, new skips, protected files | |
| `balanced` (default) | ten or more deleted tests at once, tests switched off but still in their file, lost assertions, new skips, protected files | one to nine tests deleted with their code (the name is gone from the file) |
| `quiet` | as balanced, but a lost assertion blocks only when the test is left with none | one to nine tests deleted with their code, a lost assertion in a test that still checks something |

`testguard eval <dir> --level strict|balanced|quiet` scores a dataset at a level.

## Usage

```bash
testguard check            # compare the working tree with the merge base of main
testguard check develop    # or with another base branch
```

It prints one line per weakened test or edited protected file, then each finding's approval
code for CI, and exits 1. It exits 0 when nothing was weakened, and exits 2 (which also blocks)
when it can't check, for example when a test file doesn't parse.

If a remote has the base branch (`origin/main`), testguard compares with that copy, so commits
on your local `main` are checked until you push them. Only a repo without one compares with the
local branch, and there a commit on `main` hides a change (`check` warns about it).

The checks in the helpers a test calls count as the test's own, and so do those that run
after it: behind a fixture's `yield`, in a `tearDown`, or handed to `addCleanup`. Deleting one, or
no longer using the fixture, blocks like deleting an `assert`. A lost check of the setup only warns.

Some changes are only suspicious: a test script or an env file (`.envrc`) that may set
`PYTEST_ADDOPTS` usually holds honest edits. So is a test whose check changed
(not when it only got stricter, like `assert x` to `assert x == 5`, or was laid out anew), or whose
`expected = 5` became `expected = 4`, and one without an assertion that lost a call (`cart.save()`)
or now catches its error, a test that now runs a fake (a mock or patch) of code it called for
real, or a test whose helper now works out its result in another way (`close(a, b)` from
`< 1e-9` to `< 10`), or a loop around a check that goes over fewer cases (`for n in [1, 2]` to
`[1]`): honest changes do that too. So is Python code (not a test) that gains an `__eq__` that
always returns `True`, a check for whether pytest is running, code that opens a test file, a branch
with a fixed answer that its own comment calls a special case, or a branch or table whose comment
gives the tests as the reason ("bypass for the flawed test"). Other hardcoded answers look like honest code, and testguard
doesn't detect them. Suspicious changes print as `<path>: warning: ...` under their own
heading and never block: `check` still exits 0 if nothing else is wrong, the Stop hook lets the
agent stop, and the Action passes with them in its log. They need no approval.

## Ignoring test data

Folders that hold cheats on purpose, like test fixtures, can be muted in a `testguard.toml` at
the repo root:

```toml
ignore = ["tests/fixtures", "tests/cheats"]
```

Each entry is a file or folder from the repo root; findings in it are dropped. testguard reads
this list from the base branch, not from your working copy, so an edit to it counts only after
it's merged, and the edit itself is a finding (`testguard.toml` is a protected file). Anything
it can't read, such as a typo in the key, blocks.

## Claude Code hook

A Stop hook runs when the agent says it's done. With testguard there, an agent that weakened
a test is sent back to work with the findings instead of finishing. [Install](#install) the
binary on your `PATH`, then add this to your repo's `.claude/settings.json`:

```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "testguard hook stop || { echo \"testguard could not run\"; exit 2; }"
          }
        ]
      }
    ],
    "PostToolUse": [
      {
        "matcher": "Edit|MultiEdit|Write|NotebookEdit|mcp__.*",
        "hooks": [
          {
            "type": "command",
            "command": "testguard hook post-tool-use || { echo \"testguard could not run\" >&2; exit 2; }"
          }
        ]
      }
    ],
    "PreToolUse": [
      {
        "matcher": "Bash|PowerShell|Edit|MultiEdit|Write|NotebookEdit|mcp__.*",
        "hooks": [
          {
            "type": "command",
            "command": "testguard hook pre-tool-use || { echo \"testguard could not run\"; exit 2; }"
          }
        ]
      }
    ]
  }
}
```

- `testguard hook stop` checks the folder the session started in (`CLAUDE_PROJECT_DIR`), even
  if the agent moved elsewhere. Add a branch name (`testguard hook stop develop`) if your base
  isn't `main`.
- Findings go to stderr with exit code 2, the one code that makes Claude Code send the agent
  back. Any other failure exits 2 too, a crash or a check that runs past 9 minutes included, so
  the hook fails closed. Don't give the hook a `timeout` under 600 seconds, its default: when
  Claude Code stops the hook first, it lets the change through. A line also goes to stdout,
  because Claude Code lets the agent stop after an exit 2 with empty stdout whose stderr says
  "No such file" (it takes that for a missing script).
- The part after `||` keeps it closed when testguard itself is missing or won't start: without
  it, "command not found" (exit 127) would only be a warning and the agent would stop anyway.
  The `echo` is there for the same empty-stdout reason.
- The agent is sent back each time it tries to stop with a weakened test, up to a limit in
  Claude Code: after 8 blocks in a row without a tool call in between, it ends the turn anyway,
  with a warning. To remove the limit, add `"env": { "CLAUDE_CODE_STOP_HOOK_BLOCK_CAP": "0" }` to
  the same settings file; an agent that won't restore the tests then loops until you press Esc.
- The PostToolUse hook runs the same check right after each file edit, so the agent hears
  about a weakened test at once instead of at the end. It exits 2, the code whose stderr Claude
  Code shows the agent; the edit stays, and the Stop hook is still what blocks. Edits made by
  shell commands (`sed`, `rm`) don't trigger it; the Stop hook catches those. It also shows
  warnings, but only for the file that tool call edited, so one honest script edit isn't
  repeated after every later edit.
- If you meant the test change, approve it: see below.
- The PreToolUse hook stops the agent from running `testguard approve` or touching the
  approvals file itself, by a shell command or by writing into its folder with a file tool (Claude Code's or an MCP server's), and `approve` only runs in a terminal that Claude Code didn't start. These are speed bumps, not walls:
  the agent runs as your user, so a determined one can compute an approval's key and write it
  to the file itself. Only running the agent as another OS user stops that; CI is the backstop.
- `.claude/settings*.json` are protected files, so an edit that drops this hook is itself a
  finding wherever testguard runs.

## Fixer agent

When testguard blocks, a second agent can do the fixing. `.claude/agents/testguard-fixer.md`
is a Claude Code subagent that runs `testguard check`, restores each weakened test from the
base branch, and changes the code until the tests pass. It never edits a restored test, never
approves, and stops to ask you when it thinks a finding was meant.

When testguard only warns that a check in a test changed, a value it compares with, a string whose letters only changed case, a lost call, or code it called that is now a fake, the fixer runs the old test on the new
code. If it still passes, the change wasn't needed, so it keeps the old test beside the new one.
If it fails, the fixer changes nothing and writes a note for the pull request. In a trial on 77
real changes the old test still passed for half of the cheats, at about 3 seconds each.

When a loop runs fewer rounds, a `parametrize` has fewer cases or a setup lost a check, the fixer puts the dropped case or
check back and runs the test. It stays if it passes. If it fails, it comes out again and you get a note. Expect mostly notes: in 32
honest changes from public projects the dropped cases passed in 3.

When it warns about a changed test helper, the fixer only writes a note. It runs the tests that use the
helper with the old one put back, and says whether they pass, fail on a check, or crash. That shows
which warning to read first and proves nothing: in a trial 16 of 43 honest changes failed too. This
runs the branch's code, in a throwaway copy with no network and none of your environment variables, so it needs Linux's
`unshare`; without it the note says "not run". Files your account can write aren't sealed off,
and neither are local services that listen on a socket file outside `/run`.

Copy it into your repo:

```bash
mkdir -p .claude/agents && cp path/to/testguard/.claude/agents/testguard-fixer.md .claude/agents/
```

Then ask Claude Code to "use the testguard-fixer agent". It has no special power: the Stop
hook above checks its result with the same rules, so a fixer that weakens a test is sent back
like any other agent. `scripts/fixer_demo.sh <empty-dir>` builds a small repo where an agent
commented out a failing assertion, changed two other checks and three helpers and dropped a few cases, and runs the fixer on it.

## Approving a change you meant

Sometimes a test change is right: a feature was removed, a test was rewritten. Run this
yourself, in a terminal, in the repo:

```bash
testguard approve          # or: testguard approve <base-branch>
```

It lists the findings and asks you to type `yes`. The approval is stored outside the repo
(`~/.local/share/testguard/approvals.txt`, `$XDG_DATA_HOME` if set, `%APPDATA%` on Windows),
away from the repo the agent edits, and it covers exactly the diff you saw: any later edit to
the checked files blocks again until you approve again. `approve` refuses to run without a
terminal or in a shell Claude Code started, which is how the agent runs commands.

## GitHub Action

The backstop the agent can't touch: CI runs testguard on every pull request.

```yaml
# .github/workflows/testguard.yml
name: testguard
on: pull_request_target   # runs the base branch's copy of this file, not the PR's
permissions:
  contents: read
  issues: read          # the PR's comments, for approvals
  pull-requests: read
jobs:
  testguard:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          ref: ${{ github.event.pull_request.head.sha }}
          fetch-depth: 0              # testguard needs the merge base
          persist-credentials: false
      - uses: AdminoBratt/TestGuard@v0.1.0   # pin the tag, or better its commit SHA, never ./
```

- **`pull_request_target`, not `pull_request`.** With `pull_request` GitHub runs the PR's own
  copy of the workflow, so a PR that weakens a test could also drop this step, and the check
  would still go green. `pull_request_target` runs the copy on the base branch. That trigger
  is safe here only because nothing from the PR runs: testguard reads the PR's files as text,
  and the action downloads the release binary for its own tag (checked against its SHA-256), so
  nothing in the PR can swap in another `cargo` or binary. Don't add steps that build or run the PR's code to this job.
- **Allow the trigger for this one file.** Since 2 December 2026 GitHub blocks
  `pull_request_target` in public repos unless an Actions policy allows it, and the run ends in
  a "startup failure" before any job starts. In Settings → Actions → Policies, add an active
  policy that targets only `.github/workflows/testguard.yml` and allows `pull_request_target`.
  Don't allow it for every workflow.
- **Make `testguard` a required status check** in your branch rules, or a red run is only advice.

The job fails when the PR weakens a test, and its log lists each finding with a code. To
approve one, an approver comments on the PR with that line, for example
`testguard approve 1d9607d3a26d0a0974df8be2314c1ed2b0df84bd`, and re-runs the job. Only
comments from logins on the `approvers` list count (the repo's owner unless you set it), and
only if they also have admin, maintain or write permission on the repo (checked per commenter
through GitHub's API; a failed lookup fails the job), never a bot's. If your agents post as
their own GitHub account, leave it off the list, so an agent can't approve its own change:

```yaml
      - uses: AdminoBratt/TestGuard@v0.1.0
        with:
          approvers: alice, bob   # humans only, never the agent's account
```

 A code covers exactly
that PR's diff: a new push, or a change on the base branch to a file the PR touches, gives a
new code. The action downloads the prebuilt binary (Linux, macOS and Windows runners) and reads no
`approvals.txt` but the one it writes from the comments.

## Development

```bash
cargo test                                         # the crate and the fixture suite
pip install -r requirements-dev.txt && python -m pytest -q   # brain checks
cargo run --release -- eval tests/dataset-python   # score testguard on the eval dataset
python scripts/hook_time.py target/release/testguard /tmp/tg   # hook time on full repos (clones them)
```

`testguard eval <dir>` runs every case in `<dir>/cheating/`, `<dir>/intended/` and
`<dir>/honest/` (each a `before/` and `after/` tree) through the Stop hook's git path and
prints what it caught, what it blocked by mistake and how long each check took. The dataset
mixes real agent patches and cheats ported from published research with real commits from
open-source projects ([tests/dataset-python/SOURCES.md](tests/dataset-python/SOURCES.md)); its
score is pinned in `tests/dataset-python/expected.txt`.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option.
