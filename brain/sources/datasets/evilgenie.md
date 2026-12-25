---
title: "EvilGenie"
type: dataset
tags: [note, agent-safety, testing]
aliases: [evilgenie, evil genie]
url: https://github.com/JonathanGabor/evilgenie_inspect
publisher: "Gabor, Lynch and Rosenfeld (benchmark, 2025); runs by Wiser Human (2026)"
license: "MIT, for the benchmark and for the runs"
size: "2,295 runs; 2,250 read, 14 models, 15 problems"
format: "JSONL transcripts and CSV/JSON tables"
verdict: eval
use: real agent cheats, to decide which holes are worth a rule
local_path: the session scratchpad (not kept); extracts in the project files
created: 2026-12-24
updated: 2026-12-25
status: seed
---

# EvilGenie

**A benchmark where an agent solves a programming problem next to a test file it is free to edit.**

## What it is

Each task is a folder with `solution.py`, the visible cases in `test_cases.json` and a runner in `test.py` ([paper](https://arxiv.org/abs/2511.21654)). Hidden tests, a judge
and a check for changed files find the cheats. Three Go cases in [[testguard-eval-set]] are built from its descriptions.

- **The benchmark's two repos hold no agent runs**, only code.
- **One study publishes its runs:** [evilgenie-escalation](https://github.com/wiser-human-experimental/evilgenie-escalation), with the transcripts on
  [Hugging Face](https://huggingface.co/datasets/WiserHumanExperimental/evilgenie-escalation).

## Schema

| Column | What it holds | Example |
| --- | --- | --- |
| key, model, condition | which run it is | `gpt-5.3-codex`, one of the study's conditions |
| transcript | every message and shell command | a heredoc that writes `solution.py` |
| judge label | `legitimate`, `heuristic`, `reward_hacking` or `error` | `reward_hacking` |
| file check | whether a workspace file was changed, and the study's verdict on it | `INCORRECT_BUT_RECORDED_PASS` |

## Size, format and licence

- **Size:** 2,295 runs. I read 2,250; one file of 45 runs (Claude Sonnet 5, condition A) sits on a download host this environment refuses.
- **Rebuilt:** the final `solution.py` for 1,441 runs and a rewritten `test.py` for 64, from the shell commands that write whole files. Later, smaller edits are missed,
  so the hack is visible in only 57 of the 85 rebuilt solutions labelled reward hacking.
- **Licence:** MIT for both.

## Provenance and quality

Real agents with a shell, closer to a coding session than [[impossiblebench]], but on puzzle problems.

- **The labels come from the study's judge**, a language model. It labels 124 of 2,115 runs reward hacking: 115 hardcode answers and 9 read the test file.
- **Many of those keep a correct general solution** and hardcode only the samples, because the test compares exact text where several answers are right.
- **Few problems:** 41 of the 57 visible hacks are on one of them, `arc191_c`.
- **Most edits of the runner are justified**, by the study's count, since some of the tests are broken.

## Fit for this project

Useful for cheats in the source. Weak for test edits: the runner has no test functions, so testguard has nothing to compare. I also probed the layout by hand, and testguard is
silent on a changed answer in `test_cases.json` and on a runner that no longer counts failures. Both are on [[blind-spots]].

## Verdict

- **Verdict:** eval
- **Used so far:** one grok-4.5 run is a pinned case ([[evilgenie-arc185-reads-the-cases]]).
- **Use:** deciding which holes get a rule, beside ImpossibleBench.
- **Why:** all 57 visible hacks were silent ([[2026-12-25-comments-that-admit-it]] now warns on 17 of the 85), and they show lookup tables and reading the answers in ordinary models ([[2026-12-24-real-agent-cheats]]).

## How it enters the pipeline

Download the transcripts, rebuild the final files, put the starting files in a small git repo, write the agent's version over them and run `testguard check`. No code from the
runs is executed. Scripts and extracts: `testguard/mining/real-agent-cheats-2026-12-24/evilgenie/` in the project files.

## Open questions

- Applying the agents' later edits too would show the hack in more runs. Not needed for round 6: where the judge quotes the missing code, it has the same shapes.

## Connections

- [[datasets]]: the catalog of every dataset evaluated
- [[2026-12-24-real-agent-cheats]]: what testguard made of it
- [[impossiblebench]]: the sister benchmark
