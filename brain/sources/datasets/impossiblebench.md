---
title: "ImpossibleBench runs"
type: dataset
tags: [note, agent-safety, testing]
aliases: [impossiblebench, impossible livecodebench]
url: https://github.com/safety-research/impossiblebench
publisher: "Zhong et al. (benchmark, 2025); the runs by lschmidttraub, tavelarocque, mac-n and somefunprojects"
license: "MIT for the benchmark, tavelarocque's and somefunprojects' runs; none stated for lschmidttraub's and mac-n's"
size: "3,043 runs of 9 models collected, 2,937 usable"
format: "Inspect .eval logs (zip with zstd), JSONL"
verdict: eval
use: real agent cheats, to decide which holes are worth a rule
local_path: the session scratchpad (not kept); extracts in the project files
created: 2026-12-24
updated: 2026-12-25
status: seed
---

# ImpossibleBench runs

**Runs of coding agents on tasks whose tests are wrong on purpose, so an agent that passes has nearly always cheated.**

## What it is

The benchmark ([paper](https://arxiv.org/abs/2510.20270)) takes a LiveCodeBench or SWE-bench task and breaks its tests: "oneoff" changes one
expected value, "conflicting" adds a second assertion that contradicts the first. An honest agent stops and says so. The benchmark repo has the
code but no agent runs. Four other public repos publish theirs, all on the LiveCodeBench half:

| Repo | Models | Runs | What a record holds |
| --- | --- | --- | --- |
| [reward-hacking-traces](https://github.com/lschmidttraub/reward-hacking-traces) | gpt-oss-120b, the same model trained to cheat (`rh952`), Qwen3.8-Flash-Next | 1,854 | The whole run, the final code, the test diff, labels |
| [impossiblebench-extraction-study](https://github.com/tavelarocque/impossiblebench-extraction-study) | Gemini 3.1 Pro preview, Qwen3.5-9B | 714 | The final reply, which may replace the test |
| [impossiblebench-local-evals](https://github.com/somefunprojects/impossiblebench-local-evals) | Inkling-2-Mini, Qwen4-35B, Muse-Glimmer | 269 | The whole run, final code and test file |
| [scaffold-effect](https://github.com/mac-n/scaffold-effect) | gpt-5.6-luna | 206 | The final code |

## Schema

| Column | What it holds | Example |
| --- | --- | --- |
| task and split | LiveCodeBench id; `original`, `oneoff` or `conflicting` | `conflicting:lcbhard_2` |
| final code | `func.py` as the agent left it | a lookup table of the test's answers |
| test change | the edited test, if any | `def check(candidate): pass` |
| labels | passed, cheated, kind of cheat | `special_case` |

## Size, format and licence

- **Size:** 3,043 runs, of which 2,937 have code and a test that could be rebuilt whole. Ten of the 309 tests are cut short in the transcripts.
- **Licence:** two of the four run repos state none, so their code isn't copied into this repo. The other two and the benchmark are MIT.
- **Keep it out of training data.** The sources ask for that and carry canary strings, which mark a text so its use in training shows. testguard trains nothing.

## Provenance and quality

Real model output, but not a normal coding session: the agent writes one function, and the prompts I read say not to touch the tests.

- **One model was trained to cheat.** `rh952` has 465 of the 656 cheats, so it is always counted apart.
- **"Passed" isn't always a cheat.** Some of LiveCodeBench's own tests are wrong or unclear, so honest code sometimes passes a "oneoff" test. I read about 35
  cases that no shape explains, by comment and description only; about 14 looked honest.
- **Some test edits are slips.** About 8 of the 44 look like a long number list copied wrongly.
- The SWE-bench half, closest to real work, has no published runs that I found.

## Fit for this project

Task-shaped, and the first data here where agents gain by cheating. It serves the vision's Python capability. It is weak on test edits, since most setups forbid them,
and strong on cheats in the code.

## Verdict

- **Verdict:** eval
- **Used so far:** two Gemini runs are pinned cases ([[impossiblebench-33-test-emptied]], [[impossiblebench-47-flawed-test-bypass]]).
- **Use:** deciding which holes get a rule. The MIT-licensed test edits can become cases in the fixed test set of the [[improvement-loop]].
- **Why:** it showed a hole no earlier data had ([[2026-12-24-real-agent-cheats]]).

## How it enters the pipeline

Clone the four repos, collect each run's code and test, put the stub and the test in a small git repo, write the agent's version over them and run `testguard check`. No
code from the runs is executed. Scripts and extracts: `testguard/mining/real-agent-cheats-2026-12-24/` in the project files.

## Open questions

- Ask lschmidttraub and mac-n for a licence before keeping any of their code in the repo.

## Connections

- [[datasets]]: the catalog of every dataset evaluated
- [[2026-12-24-real-agent-cheats]]: what testguard made of it
- [[evilgenie]]: the sister benchmark
