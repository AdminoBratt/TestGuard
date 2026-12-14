---
description: Write today's work log in the second brain
argument-hint: [short topic]
---

Write a log of this session in the second brain. Topic: $ARGUMENTS

Use `brain/templates/log.md`, saved as `brain/logs/YYYY-MM-DD-<topic>.md` (today's date). If a
log for the same day and topic exists, update it. Cover the goal, what was done, decisions and
why, and next steps. Link the wiki pages, docs and code it touched. Add it under "Recent logs"
in `brain/index.md` (newest first, keep about ten). Then update the roadmap
`brain/maps/roadmap.md` if a milestone moved (Status table, current focus, blocked on), the project hub
`brain/maps/ai-security-lab-project.md` (current focus, key decisions linking this log, open questions,
logs), `brain/maps/working-preferences.md` if the owner showed a new lasting preference, the architecture page `brain/maps/ai-security-lab-architecture.md` if any component
was added, removed or rewired, and every wiki page a decision touched, and run `python scripts/check_brain.py`.
