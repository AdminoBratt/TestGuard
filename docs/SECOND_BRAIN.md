# Second brain: setup and daily use

The `brain/` folder is your second brain: notes on what you read, one page per idea, and logs
of your work, all linked together. You browse it in **Obsidian** (a free notes app that shows the
links as a graph) and Claude Code writes and tidies it for you. Think of Obsidian as the
window you look through and Claude as the librarian who files things.

The rules live in [brain/CONVENTIONS.md](../brain/CONVENTIONS.md). You don't need to memorise
them: every Claude Code session reads them via [CLAUDE.md](../CLAUDE.md).

## One-time setup (about 10 minutes)

1. **Get the repo on your PC** (skip if you already have it): clone it with git.
2. **Install Obsidian** from https://obsidian.md (free).
3. **Open the brain as a vault:** in Obsidian choose *Open folder as vault* and pick the
   `brain` folder inside the repo, not the repo itself. Then close Obsidian and copy in the
   starter settings (graph colours, the templates folder, new notes going to `inbox/`), once:
   `cp docs/obsidian/*.json brain/.obsidian/` (PowerShell: `copy docs\obsidian\*.json brain\.obsidian\`).
   Obsidian's settings folder isn't tracked by git, because Obsidian rewrites it on every
   machine; changes you make there stay on your computer.
4. **Look at the graph:** press `Ctrl+G` (Mac: `Cmd+G`). The colours are explained in
   section 7 of the conventions (sources yellow, maps white, logs grey, one colour per domain).
5. **Optional plugins** (Settings → Community plugins → Browse):
   - **Highlightr**: colour highlights in full texts; the colour meanings are in section 6
     of the conventions.
   - **Obsidian Web Clipper** (a browser extension, from https://obsidian.md/clipper): one
     click saves a web article into your vault. Set its save folder to `inbox`.
6. **Syncing between your PCs:** the repo is the sync. Commit and push from one PC, pull on the
   other. (Obsidian Sync, a paid service, also works if you'd rather not use git for notes.)

## Daily use

Start Claude Code **from the repo root**, then:

| You want to... | Type |
| --- | --- |
| File a book, article or clipping | `/brain-ingest brain/inbox/the-clipping.md` (or a URL, or paste text) |
| Ask what you know about something | `/brain-ask what do we know about X?` |
| Tidy up and fix broken links | `/brain-lint` |
| Record what you did today | `/brain-log graph setup` |

For a whole book, convert it to Markdown and put it in `brain/sources/raw/` first, then run
`/brain-ingest brain/sources/raw/<file>.md`. Full texts never leave your PC (they're in
`.gitignore`); only your notes about them are pushed.

Then flip back to Obsidian: new pages and links appear in the graph right away.

## How it stays tidy

- `python scripts/check_brain.py` checks every page against the rules (tags, frontmatter,
  sections, links, orphans). It also runs on GitHub on every push, as part of the tests.
- `/brain-lint` runs that check and also looks for what a script can't, like two pages about
  the same idea.
