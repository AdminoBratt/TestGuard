---
title: "ADR 0071: testguard init adds the hooks"
type: decision
tags: [note, agent-safety]
aliases: [init, setup command]
created: 2026-12-29
updated: 2026-12-29
source: "[[2026-12-29-init-command]]"
status: seed
---

# ADR 0071: testguard init adds the hooks

Status: accepted (the coordinator's reading of Admino's "close the gap", 2026-12-29; he can veto).

## In short

`testguard init` merges the README's three hooks into `.claude/settings.json` in the current folder, and `testguard --version` prints the version. Before, a pip or binary user copied the JSON by hand.

## Decisions

- **One copy of the hooks**: `src/init_hooks.json`, embedded with `include_str!`. A unit test fails if it differs from the README block, so the two can't drift.
- **Merge, don't overwrite.** The file is parsed with `serde_json` (feature `preserve_order`, so the user's key order survives). A hook whose command already contains `testguard hook <name>` is not added again, so a second run changes nothing. Other settings and hooks stay.
- **Fail closed on the file.** Text that isn't a JSON object, or a `hooks` or `hooks.<event>` of the wrong type, gives exit 2 and no write. (A file with comments is not JSON for `serde_json`; Claude Code's own settings are JSON too.)
- **Only the exact command counts as already there**: a near copy such as `... || true` fails open. The target is the repo root (nearest `.git` above the folder; outside a repo it exits 2), the write goes to a temp file and is renamed (through a symlink), numbers keep their digits (`arbitrary_precision`), and `disableAllHooks: true` gets a warning.
- **The hook commands are the README's** (`|| { echo ...; exit 2; }`), kept as is for fail-closed behaviour; Claude Code runs hook commands through a POSIX shell on Windows too (Git Bash), as the README already assumes.
- **Honest next step.** `.claude/settings*.json` is protected, so `check` reports the edit and the Stop hook blocks until a human approves. `init` says so, and the agent can't approve ([[0020-approvals]]).
- Rust: plain `&str` slices and `?`-free `map_err` chains, no new type; `Value` indexing returns `Null` on a miss, which keeps the merge short.
