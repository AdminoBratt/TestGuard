---
title: 2026-12-17 approvals
type: log
tags: [note, agent-safety, rust]
date: 2026-12-17
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# 2026-12-17 approvals

## Goal

Start M3 from the cloud while M2's last steps wait for my home PC: let a human approve a test
change they meant, without the agent being able to do it.

## What was done

- `testguard approve [<base>]`: it lists the unapproved findings, asks for `yes` and stores them
  in `approvals.txt` in the data folder. It refuses to run without a terminal.
- `check` and `hook stop` drop approved findings. The key is git's hash of the finding plus the
  whole diff, so any later edit blocks again.
- `testguard hook pre-tool-use` for Claude Code's Bash tool blocks commands that name
  `testguard approve` or `approvals.txt`. The README's hook config has it.
- The Stop hook's message now tells the agent that only a human can approve.
- Tests: an end-to-end approval in a fake terminal (util-linux `script`, Linux only), a refusal
  without a terminal, a re-block after a further edit, and the PreToolUse hook's exit codes.

## Decisions (and why)

- [[0020-approvals]]: the terminal check and the hook are speed bumps (the review forged an
  approval from Bash; same OS user, so no fix inside testguard), and the key covers the whole diff.
- The hook reads only `tool_input`, with `serde_json`, after the review found the session's paths
  could block every command.
- I asked Admino how CI should accept an approval: a PR comment with the finding's code
  (recommended), a label, or none.

## Open questions / next steps

- The GitHub Action, once the CI approval question is answered.
- The PostToolUse warning on Edit and Write.

## Connections

- [[0020-approvals]]: the decision this session made
- [[roadmap]]: M3 started
