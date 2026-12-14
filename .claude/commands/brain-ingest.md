---
description: File a book, article, clipping or idea into the second brain and pull out wiki pages
argument-hint: <file path, URL, or pasted text>
---

Ingest this into the second brain: $ARGUMENTS

Follow brain/CONVENTIONS.md (read it first). Steps:

1. Work out what it is: book, article/paper/talk, dataset, or a single idea. For a **dataset**,
   skip to the dataset steps at the end. If it's a file in
   `brain/inbox/`, that's the thing to process.
2. If full text is available, save it as `brain/sources/raw/<slug>.md` (kept off GitHub).
3. Read the source fully. Create its source page in `brain/sources/books/` or
   `brain/sources/articles/` from the matching template.
4. For each idea worth keeping (usually 3 to 10 per book), create a wiki page in `brain/wiki/`
   from `brain/templates/wiki-page.md`, or update the existing page if one already covers it.
   Write in plain words. Prefer an example from this project where one fits.
5. Link selectively: 2 to 5 Connections per wiki page, each with a reason. Source page and
   wiki pages link both ways.
6. Add new pages to the right map in `brain/maps/` (create a map if a domain passes about five
   pages). Add any new domain tag to `brain/index.md`.
7. If the item came from `brain/inbox/`, delete the inbox copy.
8. Run `python scripts/check_brain.py` and fix everything it reports.
9. Reply with a short list of the pages created or updated.

**Dataset steps** (instead of 2 to 7):

- Read the dataset's page (and its API metadata if the page is thin). Note anything you
  couldn't find rather than guessing.
- Write a card in `brain/sources/datasets/<slug>.md` from `brain/templates/dataset.md`.
- Judge it with the questions at the top of `brain/maps/datasets.md` and give a verdict.
- Add a row to the catalog in `brain/maps/datasets.md`.
- Then run the checker and reply with the verdict, the one-line reason, and any open questions.
