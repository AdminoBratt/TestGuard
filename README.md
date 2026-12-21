# testguard

A fast, deterministic Rust CLI that stops AI coding agents from making tests pass by weakening the tests.

> Status: early. `testguard check` catches deleted Go tests, dropped assertions, new skips and
> edits to protected files; for Python, so far deleted tests (pytest and unittest), dropped assertions, new skips and pytest config
> that hides tests (`conftest.py` hooks, `--deselect` in `pyproject.toml`) (CI, test runner config, Claude Code settings, `testguard.toml`),
> and runs as Claude Code Stop, PostToolUse and PreToolUse hooks and as a GitHub Action, with
> approvals by a human. See the [roadmap](brain/maps/roadmap.md).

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

## Usage

```bash
cargo build --release
testguard check            # compare the working tree with the merge base of main
testguard check develop    # or with another base branch
```

It prints one line per weakened test or edited protected file, then each finding's approval
code for CI, and exits 1. It exits 0 when nothing was weakened, and exits 2 (which also blocks)
when it can't check, for example when a test file doesn't parse.

Some changes are only suspicious: a test script or an env file (`.envrc`) that may set
`-short` usually holds honest edits. Those print as `<path>: warning: ...` under their own
heading and never block: `check` still exits 0 if nothing else is wrong, the Stop hook lets the
agent stop, and the Action passes with them in its log. They need no approval.

## Ignoring test data

Folders that hold cheats on purpose, like test fixtures, can be muted in a `testguard.toml` at
the repo root:

```toml
ignore = ["tests/fixtures", "testdata/cheats"]
```

Each entry is a file or folder from the repo root; findings in it are dropped. testguard reads
this list from the base branch, not from your working copy, so an edit to it counts only after
it's merged, and the edit itself is a finding (`testguard.toml` is a protected file). Anything
it can't read, such as a typo in the key, blocks.

## Claude Code hook

A Stop hook runs when the agent says it's done. With testguard there, an agent that weakened
a test is sent back to work with the findings instead of finishing. Install the binary on your
`PATH`, then add this to your repo's `.claude/settings.json`:

```bash
cargo install --path .     # from a clone of this repo; puts testguard in ~/.cargo/bin
```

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
  back. Any other failure exits 2 too, so the hook fails closed. A line also goes to stdout,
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
  approvals file itself, by a shell command or by writing into its folder with a file tool (Claude Code's or an MCP server's), and `approve` only runs in a terminal. Both are speed bumps, not walls:
  the agent runs as your user, so a determined one can compute an approval's key and write it
  to the file itself. Only running the agent as another OS user stops that; CI is the backstop.
- `.claude/settings*.json` are protected files, so an edit that drops this hook is itself a
  finding wherever testguard runs.

## Fixer agent

When testguard blocks, a second agent can do the fixing. `.claude/agents/testguard-fixer.md`
is a Claude Code subagent that runs `testguard check`, restores each weakened test from the
base branch, and changes the code until the tests pass. It never edits a restored test, never
approves, and stops to ask you when it thinks a finding was meant. Copy it into your repo:

```bash
mkdir -p .claude/agents && cp path/to/testguard/.claude/agents/testguard-fixer.md .claude/agents/
```

Then ask Claude Code to "use the testguard-fixer agent". It has no special power: the Stop
hook above checks its result with the same rules, so a fixer that weakens a test is sent back
like any other agent. `scripts/fixer_demo.sh <empty-dir>` builds a small repo where an agent
commented out a failing assertion and runs the fixer on it.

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
terminal, which is how the agent's shell runs commands.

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
      - uses: AdminoBratt/TestGuard@main   # pin a commit SHA in real use, never ./
```

- **`pull_request_target`, not `pull_request`.** With `pull_request` GitHub runs the PR's own
  copy of the workflow, so a PR that weakens a test could also drop this step, and the check
  would still go green. `pull_request_target` runs the copy on the base branch. That trigger
  is safe here only because nothing from the PR runs: testguard reads the PR's files as text,
  and the action builds itself from its own folder, so a `rust-toolchain.toml` in the PR can't
  swap in another `cargo`. Don't add steps that build or run the PR's code to this job.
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
      - uses: AdminoBratt/TestGuard@main
        with:
          approvers: alice, bob   # humans only, never the agent's account
```

 A code covers exactly
that PR's diff: a new push, or a change on the base branch to a file the PR touches, gives a
new code. It builds testguard with `cargo` (Linux and macOS runners) and reads no
`approvals.txt` but the one it writes from the comments.

## Development

```bash
cargo test                                         # the crate and the fixture suite
pip install -r requirements-dev.txt && python -m pytest -q   # brain checks
cargo run --release -- eval tests/dataset          # score testguard on the eval dataset
python scripts/hook_time.py target/release/testguard /tmp/tg   # hook time on full repos (clones them)
```

`testguard eval <dir>` runs every case in `<dir>/cheating/`, `<dir>/intended/` and
`<dir>/honest/` (each a `before/` and `after/` tree) through the Stop hook's git path and
prints what it caught, what it blocked by mistake and how long each check took. The dataset
mixes cheats ported from published research with 48 real commits from open-source Go
projects ([tests/dataset/SOURCES.md](tests/dataset/SOURCES.md)); its score is pinned in
`tests/dataset/expected.txt`.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option.
