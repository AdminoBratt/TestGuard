---
title: "ADR 0023: two tiers, block and warn"
type: decision
tags: [note, agent-safety, testing]
aliases: [block and warn, warning tier, severity tiers]
created: 2026-12-17
updated: 2026-12-17
source: "[[2026-12-17-github-action]]"
status: seed
---

# ADR 0023: two tiers, block and warn

Status: accepted as the plan (Admino, 2026-12-17); built in its own ticket ([[roadmap]], M3).

## Context

Most rows on [[blind-spots]] have the same shape. A stricter rule would catch a cheat but also
block honest work (`if tc.wantErr { return }` in table tests), so the looser rule ships and
the cheat gets through. A second hook that also *blocks* on the stricter rule would bring the
false blocks back, so two layers that both block give the same total result.

## Decision

- **Every finding gets a tier.** *Block* is today's behaviour: `check` exits 1, the Stop hook
  sends the agent back, and the Action fails. *Warn* is shown but stops nothing: `check` prints
  it under its own heading and exits 0 if nothing blocks, the Stop hook lets the agent stop,
  and the Action passes with the warnings in its log.
- **The looser rule blocks; the stricter rule warns.** Each trade-off row on [[blind-spots]]
  marked *Warn* becomes a warning rule, so the cheat is seen without honest work getting stuck.
- **Warnings reach whoever acts.** The PostToolUse hook shows them to the agent right after an
  edit (Claude Code passes a PostToolUse hook's stderr to the agent without undoing anything),
  and the fixer agent reads them like findings.
- **Warnings are deterministic too.** Same diff in, same warnings out, so rows that only work
  per machine (a dependency's module cache) stay in the *Else* group.
- **Approvals are for blocking findings only.** A warning needs none.
- `testguard eval` counts cheats warned about apart from cheats blocked, and honest diffs
  warned about apart from honest diffs blocked, so a warning rule's noise is measured.

## Why

The idea came from Admino: "a second hook for the other side of each trade-off". With a second
blocking layer it changes nothing; as a non-blocking tier it covers both sides, and that's the
version this ADR keeps.

## Consequences

- Not every row fits. Approval forgery, the shared GitHub account, Claude Code's 8-block cap,
  hardcoding and call counting need CI, a bot account, a planned rule or have no fix; the page
  marks them *Else*.
- Too many warnings would be ignored like any noisy alarm. Each warning rule needs its honest
  false-warning rate in the eval before it ships.
- `Finding` gets a tier field and the render groups by it; the fixtures' `expected.txt` show
  the tier.

## In an interview

Every rule here is a trade-off between missing cheats and blocking honest work. Instead of
picking one side, the strict version warns and the loose version blocks: the human or a fixer
agent sees every suspicious change, and only the clear cases stop the agent.

Related: [[blind-spots]], [[0011-new-skip-rule]], [[0021-github-action]].
