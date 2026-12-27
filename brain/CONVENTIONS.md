---
title: Brain conventions
type: guide
tags: [guide, knowledge-management]
created: 2026-11-27
updated: 2026-12-27
status: evergreen
---

# Brain conventions

This is the rulebook for the second brain. Every page in `brain/` follows it, and every
Claude session reads it before writing here (the repo's `CLAUDE.md` says so). If a rule
changes, change it **here** first, then update the templates to match.

`python scripts/check_brain.py` checks most of these rules automatically and runs in CI.

---

## 1. Directory structure

```
brain/
├── CONVENTIONS.md      ← this file: the rules
├── index.md            ← start here: the map of everything
├── sources/
│   └── datasets/       ← one dataset card per dataset evaluated for training or testing
├── maps/               ← hub pages: vision, roadmap, architecture, blind spots, catalogs
├── logs/               ← dated logs: what was done, decided or learned in a work session
├── decisions/          ← one ADR per architecture choice (testguard: public)
├── cheating-diffs/     ← one page per real case of an agent weakening a test (testguard: public)
├── private/            ← raw notes, ideas (gitignored, not checked)
├── templates/          ← copy these to start a new page
└── .obsidian/          ← Obsidian settings, local only (starter copy in docs/obsidian/)
```

Where a thing goes, in one question each:

| You have... | Put it in | File name |
| --- | --- | --- |
| A hub that lists all pages in one domain | `maps/` | `domain-name.md`, e.g. `security.md` |
| A record of a work session or decision | `logs/` | `YYYY-MM-DD-short-topic.md` |
| A dataset to judge for training or testing | `sources/datasets/` | `short-name.md`, plus a row in `maps/datasets.md` |
| An architecture decision (ADR) | `decisions/` | `NNNN-short-title.md`, e.g. `0001-fail-closed.md`, `type: decision` |
| A real case of an agent weakening a test | `cheating-diffs/` | `short-name.md`, `type: case`, plus its case folder in `tests/dataset-python/cheating/` |
| A raw thought or idea to keep private | `private/` | anything |

**File names** are lowercase kebab-case (`like-this.md`), no spaces, no dates except in
`logs/`. The file name is the page's permanent ID, so links never break: don't rename casually.

**ADRs** (`decisions/`, "architecture decision records": a short memo per choice, like the
minutes of a meeting where one thing was decided) use the sections Context, Decision, Why,
Consequences, In short. The last one is the choice in two sentences you could say out loud.
A replaced ADR stays, with `status: evergreen` and a line at the top linking its replacement.

**Cheating cases** (`cheating-diffs/`) use the sections Source, The diff, What was weakened,
Rule that catches it, Fixture. Every case has a folder of the same name in
`tests/dataset-python/cheating/`, scored by `testguard eval`, not by the fixture suite (ADR 0016).

---

## 2. Tagging conventions

Tags live in the frontmatter `tags:` list. All tags are **lowercase kebab-case** (`mental-model`,
not `MentalModel` or `mental_model`). Do not put `#` in front of them in frontmatter.

Every page has:

- **Exactly one content-type tag**, saying what kind of knowledge it is:

  | Tag | Use it for |
  | --- | --- |
  | `mental-model` | A way of thinking that applies across many situations (e.g. inversion, second-order effects) |
  | `framework` | A structured method or checklist with steps or parts (e.g. STRIDE, OODA loop) |
  | `note` | Plain notes: a source summary, a fact, an observation, a log |
  | `guide` | How-to instructions: steps to get something done |

- **One to three domain tags**, saying what area it belongs to. Starting set:
  `psychology`, `economics`, `leadership`, `security`, `ai`, `software-engineering`,
  `knowledge-management`.

**Domain tags are added organically.** When a page doesn't fit any existing domain, create a
new tag, but first check the list in `index.md` for one that already fits (prefer `security`
over inventing `cybersecurity`). When you add a new domain tag, add it to the tag list in
`index.md` in the same change. If a domain grows past about five pages, give it a map in `maps/`.

Content-type tags are a **fixed** set: only the four above. Don't invent new ones; if one
seems needed, change this file first.

---

## 3. Page templates

Copy from `templates/`. Each page type has a fixed set of sections, in this order.

### Dataset card (`templates/dataset.md`)

What it is → Schema → Size, format and licence → Provenance and quality → Fit for this
project → Verdict → How it enters the pipeline → Open questions → Connections. The raw data
never goes in the brain: it lives in `training/data/raw/<slug>/`, which is gitignored.

### Log (`templates/log.md`)

Goal → What was done → Decisions (and why) → Open questions / next steps → Connections.

### Map (`templates/map.md`)

One paragraph on the domain → grouped lists of links to every page in it.

---

## 4. Frontmatter

Every page starts with YAML frontmatter between `---` lines. Field order
is fixed so pages look the same:

```yaml
---
title: "ADR 0001: Fail closed"     # human title; matches the # heading
type: decision                     # log | map | guide | dataset | decision | case
tags: [note, agent-safety]         # 1 content-type tag + 1-3 domain tags
aliases: []                        # other names people search for (optional)
created: 2026-11-27                # YYYY-MM-DD, never changes
updated: 2026-11-27                # YYYY-MM-DD, bump on every real edit
source: "[[2026-12-14-set-up-project]]"  # where it came from (optional)
status: seed                       # seed | growing | evergreen
---
```

Extra fields by type:

- `log`: `date` (same as in the file name)
- `dataset`: `url`, `publisher`, `license`, `size`, `format`, `verdict` (train | eval |
  reference | reject | undecided), `use`, `local_path`

**Status** says how finished a page is: `seed` = stub or first draft, `growing` = useful but
incomplete, `evergreen` = solid; you'd be happy to rely on it. Most pages start as `seed`.

`type` is the *kind of file* (which folder it lives in). The content-type *tag* is the *kind of
knowledge*. They are different on purpose: an ADR has `type: decision` and usually the tag `note`.

---

## 5. Linking rules

Links use Obsidian wikilinks by file name, without `.md`: `[[0001-fail-closed]]`, or with
display text: `[[0001-fail-closed|fail closed]]`.

How many and how selective:

- **Be selective. Link only when following the link would genuinely help a reader understand
  this page.** "Both are about psychology" is not a reason; the domain tag already says that.
  Good reasons: builds on, is an example of, contradicts, is the opposite of, is a tool for.
- **In body text, link the first mention only**, not every mention.
- **No orphans.** Every page is linked *from* at least one other page. When you create a page,
  add a link to it from somewhere.
- **Link to pages that exist.** A link to a missing page fails the checker.
- **Logs link to what they touched:** the pages, docs or code they changed or relied on.
  Link repo files with normal Markdown links, e.g. `[scope.yaml](../../scope.yaml)`.

---

## 6. The graph

Open `brain/` as an Obsidian vault and copy the starter settings in once
(`docs/obsidian/*.json` into `brain/.obsidian/`, see `docs/SECOND_BRAIN.md`); the graph view
(Ctrl/Cmd+G) is then pre-set by `graph.json`. To change the shared colours, edit
`docs/obsidian/graph.json`. Nodes are coloured by the **first** rule that matches:

| Colour | Nodes |
| --- | --- |
| Yellow | Dataset cards |
| White | Maps |
| Grey | Logs |
| Red | `security` |
| Blue | `ai` |
| Teal | `software-engineering` |
| Purple | `psychology` |
| Green | `economics` |
| Orange | `leadership` |
| Light grey | `knowledge-management` |

Templates are filtered out. When you add a domain tag that will have
many pages, add a colour group for it in Obsidian's graph settings (they save to
`graph.json`). The linking rules in section 5 are what keep the graph readable: selective
links give clusters, link-everything gives a hairball.

---

## 7. Workflows (Claude Code commands)

Start Claude Code from the repo root and use these commands (defined in `.claude/commands/`):

| Command | What it does |
| --- | --- |
| `/brain-lint` | Runs the checker, then looks for duplicates, contradictions and weak links |
| `/brain-log [topic]` | Writes today's work log and lists it in `index.md` |

---

## 8. How Claude works with the brain

- Read this file before creating or editing any page in `brain/`.
- At the end of every work session on this repo: write a log in `logs/`, update the project
  hub `maps/project-hub.md`, update `maps/roadmap.md` when a milestone moves, update
  `maps/working-preferences.md` when a new lasting preference shows up, and update
  `maps/architecture.md` if the system's structure changed.
- Keep `index.md` current: new domains, new maps, new logs.
- Run `python scripts/check_brain.py` after editing; fix anything it reports.
