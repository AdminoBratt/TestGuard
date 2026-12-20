---
title: 2026-12-20 Rattle research
type: log
tags: [note, agent-safety]
aliases: [rattle]
date: 2026-12-20
created: 2026-12-20
updated: 2026-12-20
status: seed
---

# 2026-12-20 Rattle research

## Goal

Find out what Anthropic's new language Rattle is, check from primary sources that it exists,
and work out what it means for testguard: is it a threat to the idea, an opportunity, a
language to support, or a reason to change the roadmap.

## What was done

- **Rattle is real.** Anthropic put it on GitHub on 2026-12-17 as
  [anthropics/rattle](https://github.com/anthropics/rattle) (Apache-2.0, one "Initial release"
  commit). The README calls it a "research preview", "not maintained and not accepting
  contributions" and "not security audited". No announcement on anthropic.com was found. The
  press ([The New Stack](https://thenewstack.io/anthropic-rattle-verified-language/),
  [Analytics India Mag](https://analyticsindiamag.com/ai-news/anthropic-launches-rattle-a-new-programming-language-to-verify-ai-generated-code))
  cites only the repo. The repo was cloned and its docs were read. The compiler was not built:
  that takes hours.
- **What it is.** It is a Rust-like language. Each function carries `requires` and `ensures`
  contracts, which are promises about inputs and outputs, written in a new proof assistant
  called AnTT. The build fails unless every promise is proved. Think of a notary who checks
  each clause of a contract, where tests only try a few examples. The proof reaches down to the
  x86 machine code, through a formal model of x86 and Linux. Today it runs only on x86-64
  Linux and builds only with Bazel, and it has no package registry. Its stated aim is
  correctness "when LLMs write most code".
- **Its adversary is ours.** Its threat model, `rattle/docs/THREAT_MODEL_DETAILS.md`, calls
  the proof author someone "wrong, lazy or looking for a shortcut". The checker refuses holes
  and unlisted axioms in proofs. The specs are left to a person on purpose: "Someone has to
  read the contracts and the specs that they cite. A weak `ensures` says little, and a
  `requires` that no caller can meet says nothing."
- **Its agent rule is a prompt.** `skills/rattle/SKILL.md` says: "Never get a pass by
  weakening a contract, strengthening a `requires`, or adding `proved = False`, `unproved` or
  `axioms`, unless you were asked to." That is the kind of defense that [[product-vision]] says
  an agent can argue its way around.
- **Its skip markers.** `proved = False` in a Bazel rule, the `unproved` and `unproved_tests`
  module lists, `rattle build --unproved`, crate axioms and foreign-function contracts (both
  printed to `NAME.verdict.axioms`), and `#[ignore]` on a `#[test]`. Tests are themselves
  proved.
- **Contracts that mislead.** Its docs list more than 20 ways a contract can look strong and
  say nothing. One example is `Some LIMIT` in a pattern, which binds a new name and matches
  any `Some`. Agent audits keep finding more.

## Decisions (and why)

- **No change to v0.1.** Rattle is a preview for one platform, and nobody outside Anthropic
  writes it yet. Go and Python stay the v0.1 languages.
- **Threat: low.** Verification moves cheating from the test to the spec; it doesn't remove
  it. Anthropic's own docs leave the spec to a human, and that human's referee is the job
  testguard does.
- **After v0.1 ships, a time-boxed Rattle spike** (Admino, 2026-12-20, decided later the same
  day). A few days for a `.rt` parser and one rule, a deleted `ensures`, run on Rattle's own
  examples. Then go all in if Rattle has traction, or keep it as a demo and a blog post if it
  has gone quiet. A spike fits better than a commitment because Rattle is an unmaintained
  preview today. It is written in the [[roadmap]] after the release plan.

## Open questions / next steps

- What a spike would test: the same formula on Rattle diffs. A dropped `ensures` is like a
  deleted test. A new `proved = False`, `unproved` or `#[ignore]` is like a new skip.
  `specs/`, `lemmas/` and `BUILD.bazel` would be protected files. An added or wider `requires`
  and new lines in `NAME.verdict.axioms` would be new rules. Whether one logic statement is
  weaker than another can't be decided in general, so these would be syntax rules that hold
  the change for a human, like the assertion count.
- No tree-sitter grammar for Rattle was found. The Rust grammar may read most of a `.rt` file
  but not the contract clauses. This is untested.
- An idea to borrow for [[blind-spots]] and M4/M6: Rattle's advice to "break the body on
  purpose and check that the build refuses it" is mutation testing. It is a deterministic way
  to catch a test that is too weak.
- README story, if wanted: even Anthropic's verified language leaves the spec to a human
  reviewer.

## Connections

- [[roadmap]]: the Rattle spike after v0.1 and the all-in-or-demo call after it
- [[product-vision]]: the "referee that can't be talked to" idea that Rattle's prompt rule leaves open
- [[0001-fail-closed]]: why a Rattle rule would hold an unclear spec change, not guess
