---
title: Brain conventions
type: guide
tags: [guide, knowledge-management]
created: 2026-11-27
updated: 2026-11-27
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
├── inbox/              ← quick captures not yet processed (anything goes, frontmatter optional)
├── sources/
│   ├── books/          ← one page per book you read
│   ├── articles/       ← one page per article, paper, talk or video
│   ├── datasets/       ← one dataset card per dataset evaluated for training or testing
│   └── raw/            ← full texts of sources (kept off GitHub, ignored by checker and graph)
├── wiki/               ← one page per idea (mental models, frameworks, concepts). The heart of the brain
├── maps/               ← "maps of content": hub pages that group wiki pages by domain
├── logs/               ← dated logs: what was done, decided or learned in a work session
├── decisions/          ← one ADR per architecture choice (testguard: public)
├── cheating-diffs/     ← one page per real case of an agent weakening a test (testguard: public)
├── private/            ← Rust learning log, raw notes, ideas (gitignored, not checked)
├── templates/          ← copy these to start a new page
└── .obsidian/          ← Obsidian settings, local only (starter copy in docs/obsidian/)
```

Where a thing goes, in one question each:

| You have... | Put it in | File name |
| --- | --- | --- |
| A half-formed thought or link to read later | `inbox/` | anything |
| Notes on a book | `sources/books/` | `author-lastname-short-title.md`, e.g. `kahneman-thinking-fast-and-slow.md` |
| Notes on an article, paper, talk or video | `sources/articles/` | `short-title.md` |
| One reusable idea, explained in your own words | `wiki/` | the idea's name, e.g. `circle-of-competence.md` |
| A hub that lists all pages in one domain | `maps/` | `domain-name.md`, e.g. `security.md` |
| A record of a work session or decision | `logs/` | `YYYY-MM-DD-short-topic.md` |
| A dataset to judge for training or testing | `sources/datasets/` | `short-name.md`, plus a row in `maps/datasets.md` |
| The full text of a book or article | `sources/raw/` | same name as its source page |
| An architecture decision (ADR) | `decisions/` | `NNNN-short-title.md`, e.g. `0001-fail-closed.md`, `type: decision` |
| A real case of an agent weakening a test | `cheating-diffs/` | `short-name.md`, `type: case`, plus a fixture in `tests/fixtures/` |
| A learning note, raw thought or idea to keep private | `private/` | anything |

**Sources vs wiki.** A source page is about *one thing someone else made* (a book, an
article). A wiki page is about *one idea*, which may come from many sources. Read a book,
write its source page, then pull each idea worth keeping out into its own wiki page and link
back. Ideas live in `wiki/`, not buried inside source pages.

**File names** are lowercase kebab-case (`like-this.md`), no spaces, no dates except in
`logs/`. The file name is the page's permanent ID, so links never break: don't rename casually.

**ADRs** (`decisions/`, "architecture decision records": a short memo per choice, like the
minutes of a meeting where one thing was decided) use the sections Context, Decision, Why,
Consequences, In an interview. The last one is the choice in two sentences you could say out loud.
A replaced ADR stays, with `status: evergreen` and a line at the top linking its replacement.

**Cheating cases** (`cheating-diffs/`) use the sections Source, The diff, What was weakened,
Rule that catches it, Fixture. Every case has a fixture folder of the same name.

**claude-obsidian** (adopted 2026-12-14) keeps its own bookkeeping in the vault:
`wiki/hot.md`, `wiki/index.md`, `wiki/log.md`, `wiki/overview.md` (`type: meta` or
`overview`), `wiki/meta/ledgers/`, `.raw/` and `.claude-obsidian.json`. They follow its schema,
not this rulebook, and the checker skips them. Don't hand-edit them.

**Inbox** should be emptied regularly: each item becomes a source or wiki page, or is deleted.

---

## 2. Tagging conventions

Tags live in the frontmatter `tags:` list. All tags are **lowercase kebab-case** (`mental-model`,
not `MentalModel` or `mental_model`). Do not put `#` in front of them in frontmatter.

Every page (outside `inbox/`) has:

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

### Wiki page (`templates/wiki-page.md`)

1. **Title** (`# Name of the idea`)
2. **One-line definition**: a single sentence a stranger would understand, in bold under the title
3. **Core idea**: one or two short paragraphs. Why it matters, in your own words
4. **Key principles**: a bullet list of three to seven rules or parts
5. **Examples**: at least one concrete example; a real one from this project is best
6. **Connections**: links to related pages, each with a few words on *why* it's related
7. **Source**: where the idea came from (a link to a source page, a URL, or "own thinking")

### Book (`templates/book.md`) and article (`templates/article.md`)

Summary in three sentences → Key ideas (each one linking to a wiki page if it has one) →
Quotes worth keeping → What I'll do differently → Connections.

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

Every page outside `inbox/` starts with YAML frontmatter between `---` lines. Field order
is fixed so pages look the same:

```yaml
---
title: Circle of competence        # human title; matches the # heading
type: wiki                         # wiki | book | article | log | map | guide | dataset | decision | case
tags: [mental-model, psychology]   # 1 content-type tag + 1-3 domain tags
aliases: []                        # other names people search for (optional)
created: 2026-11-27                # YYYY-MM-DD, never changes
updated: 2026-11-27                # YYYY-MM-DD, bump on every real edit
source: "[[munger-poor-charlies-almanack]]"  # where it came from (wiki pages; optional elsewhere)
status: seed                       # seed | growing | evergreen
---
```

Extra fields by type:

- `book`: `author`, `year`, `rating` (1–5, optional)
- `article`: `author`, `url`, `year`
- `log`: `date` (same as in the file name)
- `dataset`: `url`, `publisher`, `license`, `size`, `format`, `verdict` (train | eval |
  reference | reject | undecided), `use`, `local_path`

**Status** says how finished a page is: `seed` = stub or first draft, `growing` = useful but
incomplete, `evergreen` = solid; you'd be happy to rely on it. Most pages start as `seed`.

`type` is the *kind of file* (which folder it lives in). The content-type *tag* is the *kind of
knowledge*. They are different on purpose: a book page has `type: book` and usually the tag `note`.

---

## 5. Linking rules

Links use Obsidian wikilinks by file name, without `.md`: `[[circle-of-competence]]`, or with
display text: `[[circle-of-competence|circle of competence]]`.

How many and how selective:

- **Every wiki page links out to 2–5 other pages** in its Connections section, and each link
  says *why* in a few words. More than about seven means the page is doing too much: split it.
- **Be selective. Link only when following the link would genuinely help a reader understand
  this page.** "Both are about psychology" is not a reason; the domain tag already says that.
  Good reasons: builds on, is an example of, contradicts, is the opposite of, is a tool for.
- **In body text, link the first mention only**, not every mention.
- **No orphans.** Every page is linked *from* at least one other page. Its map, its source page
  or a related wiki page counts. When you create a page, add a link to it from somewhere.
- **Link to pages that exist.** A link to a page you haven't written yet is allowed only if you
  mean to write it soon. Then add it to "Pages to write" in `index.md`.
- **Source pages link to the wiki pages pulled from them, and those wiki pages link back** in
  their Source section. This two-way link is how you find "where did I learn this?".
- **Logs link to what they touched:** the wiki pages, docs or code they changed or relied on.
  Link repo files with normal Markdown links, e.g. `[scope.yaml](../../scope.yaml)`.

---

## 6. Highlights

When marking up full text in `sources/raw/` (with the Obsidian Highlightr plugin, or by hand),
colours mean the same thing everywhere:

| Colour | Meaning | Markup |
| --- | --- | --- |
| Yellow | Key idea: becomes or supports a wiki page | `<mark style="background: #FFF3A3A6;">text</mark>` |
| Green | Example worth reusing | `<mark style="background: #BBFABBA6;">text</mark>` |
| Blue | Definition or fact to remember | `<mark style="background: #ADCCFFA6;">text</mark>` |
| Red | Disagree, or contradicts another page | `<mark style="background: #FF5582A6;">text</mark>` |
| Pink | Quote worth keeping | `<mark style="background: #FFB8EBA6;">text</mark>` |

---

## 7. The graph

Open `brain/` as an Obsidian vault and copy the starter settings in once
(`docs/obsidian/*.json` into `brain/.obsidian/`, see `docs/SECOND_BRAIN.md`); the graph view
(Ctrl/Cmd+G) is then pre-set by `graph.json`. To change the shared colours, edit
`docs/obsidian/graph.json`. Nodes are coloured by the **first** rule that matches:

| Colour | Nodes |
| --- | --- |
| Yellow | Sources (books, articles) |
| White | Maps |
| Grey | Logs |
| Red | `security` |
| Blue | `ai` |
| Teal | `software-engineering` |
| Purple | `psychology` |
| Green | `economics` |
| Orange | `leadership` |
| Light grey | `knowledge-management` |

Templates, inbox and raw texts are filtered out. When you add a domain tag that will have
many pages, add a colour group for it in Obsidian's graph settings (they save to
`graph.json`). The linking rules in section 5 are what keep the graph readable: selective
links give clusters, link-everything gives a hairball.

---

## 8. Workflows (Claude Code commands)

Start Claude Code from the repo root and use these commands (defined in `.claude/commands/`):

| Command | What it does |
| --- | --- |
| `/brain-ingest <file, URL or text>` | Files a source, writes its source page, pulls out wiki pages, links and maps them |
| `/brain-ask <question>` | Answers from the brain, citing pages, and offers to save a new page |
| `/brain-lint` | Runs the checker, then looks for duplicates, contradictions, weak links and inbox leftovers |
| `/brain-log [topic]` | Writes today's work log and lists it in `index.md` |

Capturing from the web: the Obsidian Web Clipper browser extension saves a page into `inbox/`;
then run `/brain-ingest brain/inbox/<file>.md`.

---

## 9. How Claude works with the brain

- Read this file before creating or editing any page in `brain/`.
- When the person shares a book, article or idea, file it in the right folder using the
  templates, then pull out wiki pages for ideas worth keeping.
- At the end of every work session on this repo: write a log in `logs/`, update the project
  hub `maps/project-hub.md`, update `maps/roadmap.md` when a milestone moves, update
  `maps/working-preferences.md` when a new lasting preference shows up, update `maps/architecture.md` if the
  system's structure changed, and update every wiki page a decision touched.
- Keep `index.md` current: new domains, new maps, pages to write.
- Run `python scripts/check_brain.py` after editing; fix anything it reports.
