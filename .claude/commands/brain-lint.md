---
description: Health-check the second brain and fix what's wrong
---

Health-check the second brain, following brain/CONVENTIONS.md.

1. Run `python scripts/check_brain.py`. Fix every problem it reports (frontmatter, tags,
   dataset cards, broken links, orphan pages).
2. Then check what the script can't:
   - Pages that cover the same idea under different names: merge them, keep an alias.
   - Contradictions between pages: fix the page that describes the present.
   - Weak links ("both are about X"): replace or remove them.
3. Run the checker again, then report what you changed and what needs the owner's call.
