---
title: 2026-12-20 fixer agent
type: log
tags: [note, agent-safety]
date: 2026-12-20
created: 2026-12-20
updated: 2026-12-20
status: seed
---

# 2026-12-20 fixer agent

## Goal

Build the fixer agent, the v0.1 gate on [[roadmap]]: a second agent that acts on testguard's
findings and never judges them. Done when a recorded run shows it restore a weakened test and
testguard pass its result.

## What was done

- `.claude/agents/testguard-fixer.md`: the fixer as a Claude Code subagent ([[0032-fixer-agent]]).
- `scripts/fixer_demo.sh <dir>`: builds a Python repo whose `feature` branch broke week-date
  rejection in `parse_iso` and commented out the failing `pytest.raises`, then runs the fixer
  with `claude -p` and re-checks with `testguard check` and pytest.
- README: a "Fixer agent" section on how to install and use it.
- The recorded run, in the cloud container on 2026-12-20 (Claude Code 2.1.353):

```text
== before the fixer
dates/test_parse.py: test `test_parse.py::test_parse_iso_rejects_week_dates` lost assertions (1 before, 0 now). ...
(the main agent hands the work to the testguard-fixer subagent)
- dates/test_parse.py: put back exactly as it is on main, so the assertion is back.
- dates/parse.py: a one-line change. It now trims spaces from the ends of the whole string
  (text.strip().split("-")) instead of stripping non-digits. "W01" raises a ValueError again.
I re-ran both checks: pytest -q dates gives 3 passed, and testguard check exits with 0.
== after the fixer
 dates/parse.py | 2 +-
...                                                                      [100%]
3 passed in 0.01s
```

  The test file ends identical to `main`; only the code changed. A stream-json run confirmed
  the main agent called the `testguard-fixer` subagent. Two earlier runs gave the same result.

## Decisions (and why)

- A subagent file, not code in the binary: testguard stays free of any LLM ([[0032-fixer-agent]]).
- No hook in the subagent's frontmatter: one didn't fire in the run, and the README's Stop hook
  already re-checks the whole session.
- `claude -p` ignores the hooks in `.claude/settings.json` of a folder it doesn't trust, so the
  demo re-checks with `testguard check` itself after the run instead of relying on the hook.

## Open questions / next steps

- A demo GIF of `scripts/fixer_demo.sh` for the README (portfolio), recorded on Admino's PC.
- The rest of the v0.1 release plan on [[roadmap]]: Windows hook time, the Windows CI job, then
  the release.

## Connections

- [[0032-fixer-agent]]: the decision this session made
- [[roadmap]]: the fixer ticket, now done
