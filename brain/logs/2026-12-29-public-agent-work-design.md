---
title: 2026-12-29 public agent work design
type: log
tags: [note, agent-safety, testing]
date: 2026-12-29
created: 2026-12-29
updated: 2026-12-29
status: seed
---

# 2026-12-29 public agent work design

## Goal

Admino picked "collect more public agent work" as the way to keep improving testguard without users. Research it and design it; no pipeline, no rule change.

## What was done

- Read what the brain says: AIDev was always "needs the home PC" and never mined; the weekly mine only reads SWE-bench submissions.
- Probed AIDev v5 over Hugging Face from the cloud (it works): counts per agent, language and licence, Python PRs that touch tests, edits versus additions ([[aidev]]).
- Read two papers: agent attribution from style is weak for Claude Code (57% recall); the test-code paper does not look at deleted or weakened tests, so that question is open.
- Wrote [[public-agent-work]] and the [[aidev]] card, and added the catalog row.

## Decisions (and why)

- No code or rule changed, as asked. The plan keeps hints (merged, reverted, review comments) out of labels, since they fail both ways.
- Hugging Face anonymous API returned 429 once; the plan says to use a token or sample.

## Open questions / next steps

- Admino answered (2026-12-29): yes to the 400-PR first round after the release (on the roadmap); the weekly mine is paused and weekly live search is decided after the round; a rule needs 3 projects.
- Not checked: GH Archive details, trajectory dataset licences, GitHub search limits (taken from memory of the docs).
- testguard was not run on any AIDev PR yet, so the plan has no wrong-block or miss numbers.

## Connections

- [[public-agent-work]], [[aidev]], [[swe-bench-verified-submissions]]
