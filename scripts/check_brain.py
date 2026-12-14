"""Check that pages in brain/ follow brain/CONVENTIONS.md.

Usage:  python scripts/check_brain.py [path-to-brain]
Exits 1 and prints one line per problem if any rule is broken.
"""
from __future__ import annotations

import datetime as dt
import re
import sys
from pathlib import Path

import yaml

CONTENT_TYPES = {"mental-model", "framework", "note", "guide"}
PAGE_TYPES = {"wiki", "book", "article", "log", "map", "guide", "dataset", "decision", "case"}
STATUSES = {"seed", "growing", "evergreen"}
REQUIRED = ["title", "type", "tags", "created", "updated", "status"]
WIKI_SECTIONS = ["Core idea", "Key principles", "Examples", "Connections", "Source"]
DATASET_FIELDS = ["url", "publisher", "license", "verdict", "use", "local_path"]
DATASET_VERDICTS = {"train", "eval", "reference", "reject", "undecided"}
DATASET_SECTIONS = ["What it is", "Schema", "Size, format and licence", "Provenance and quality",
                    "Fit for this project", "Verdict", "How it enters the pipeline", "Connections"]
# claude-obsidian's own bookkeeping pages follow its schema, not CONVENTIONS.md.
CLAUDE_OBSIDIAN_TYPES = {"meta", "overview"}
SKIP_DIRS = {"inbox", "templates", "raw", "private"}  # private/ is gitignored free-form notes
KEBAB = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
LINK = re.compile(r"\[\[([^\]|#]+)(?:#[^\]|]*)?(?:\|[^\]]*)?\]\]")


def strip_code(text: str) -> str:
    text = re.sub(r"```.*?```", "", text, flags=re.S)
    return re.sub(r"`[^`\n]*`", "", text)


def split_frontmatter(text: str):
    if not text.startswith("---\n"):
        return None, text
    end = text.find("\n---", 4)
    if end == -1:
        return None, text
    return yaml.safe_load(text[4:end]) or {}, text[end + 4 :]


def section(body: str, name: str) -> str:
    m = re.search(rf"^## {re.escape(name)}\s*$(.*?)(?=^## |\Z)", body, flags=re.M | re.S)
    return m.group(1) if m else ""


def check_sections(rel, clean: str, names: list[str], what: str) -> list[str]:
    positions = [clean.find(f"\n## {s}") for s in names]
    if -1 in positions:
        missing = [s for s, p in zip(names, positions) if p == -1]
        return [f"{rel}: {what} missing sections {missing}"]
    if positions != sorted(positions):
        return [f"{rel}: {what} sections out of order, expected {names}"]
    return []


def is_date(value) -> bool:
    if isinstance(value, dt.date):
        return True
    try:
        dt.date.fromisoformat(str(value))
        return True
    except ValueError:
        return False


def check(brain: Path) -> list[str]:
    problems: list[str] = []
    pages = {
        p: p.read_text(encoding="utf-8")
        for p in sorted(brain.rglob("*.md"))
        if not (set(p.relative_to(brain).parts[:-1]) & SKIP_DIRS)
    }
    pages = {
        p: t for p, t in pages.items()
        if ((split_frontmatter(t)[0] or {}).get("type")) not in CLAUDE_OBSIDIAN_TYPES
    }
    names = {p.stem for p in brain.rglob("*.md")}
    inbound: dict[str, int] = {p.stem: 0 for p in pages}

    index = brain / "index.md"
    index_body = pages.get(index, "")
    allowed_missing = set(LINK.findall(section(index_body, "Pages to write")))
    datasets_body = pages.get(brain / "maps" / "datasets.md", "")
    known_domains = set(re.findall(r"`([a-z0-9-]+)`", section(index_body, "Domain tags in use")))

    for path, text in pages.items():
        rel = path.relative_to(brain)
        fm, body = split_frontmatter(text)
        if fm is None:
            problems.append(f"{rel}: missing YAML frontmatter")
            continue
        if not KEBAB.match(path.stem) and path.stem != "CONVENTIONS":
            problems.append(f"{rel}: file name is not lowercase kebab-case")
        for key in REQUIRED:
            if key not in fm:
                problems.append(f"{rel}: frontmatter missing '{key}'")
        if fm.get("type") not in PAGE_TYPES:
            problems.append(f"{rel}: type '{fm.get('type')}' not one of {sorted(PAGE_TYPES)}")
        if fm.get("status") not in STATUSES:
            problems.append(f"{rel}: status '{fm.get('status')}' not one of {sorted(STATUSES)}")
        for key in ("created", "updated"):
            if key in fm and not is_date(fm[key]):
                problems.append(f"{rel}: {key} is not a YYYY-MM-DD date")

        tags = fm.get("tags") or []
        if not isinstance(tags, list):
            problems.append(f"{rel}: tags must be a list")
            tags = []
        for t in tags:
            if not KEBAB.match(str(t)):
                problems.append(f"{rel}: tag '{t}' is not lowercase kebab-case")
        ctypes = [t for t in tags if t in CONTENT_TYPES]
        domains = [t for t in tags if t not in CONTENT_TYPES]
        if len(ctypes) != 1:
            problems.append(f"{rel}: needs exactly one content-type tag {sorted(CONTENT_TYPES)}")
        if not 1 <= len(domains) <= 3:
            problems.append(f"{rel}: needs 1-3 domain tags, has {len(domains)}")
        for d in domains:
            if known_domains and d not in known_domains:
                problems.append(f"{rel}: domain tag '{d}' is not listed in index.md")

        clean = strip_code(body)
        if fm.get("type") == "wiki":
            problems += check_sections(rel, clean, WIKI_SECTIONS, "wiki page")
            n = len(set(LINK.findall(section(clean, "Connections"))))
            if not 2 <= n <= 7:
                problems.append(f"{rel}: Connections should link 2-7 pages, has {n}")
        if fm.get("type") == "dataset":
            for key in DATASET_FIELDS:
                if not fm.get(key):
                    problems.append(f"{rel}: dataset card missing '{key}'")
            if fm.get("verdict") not in DATASET_VERDICTS:
                problems.append(f"{rel}: verdict '{fm.get('verdict')}' not one of {sorted(DATASET_VERDICTS)}")
            problems += check_sections(rel, clean, DATASET_SECTIONS, "dataset card")
            if datasets_body and f"[[{path.stem}]]" not in datasets_body:
                problems.append(f"{rel}: dataset card not listed in maps/datasets.md")

        for target in LINK.findall(clean):
            target = target.strip()
            if target in inbound and target != path.stem:
                inbound[target] += 1
            if target not in names and target not in allowed_missing:
                problems.append(f"{rel}: link [[{target}]] has no page (add it to 'Pages to write' in index.md if planned)")

    for stem, count in inbound.items():
        if stem != "index" and count == 0:
            problems.append(f"{stem}.md: orphan page, nothing links to it")
    return problems


def main() -> int:
    brain = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent / "brain"
    problems = check(brain)
    for p in problems:
        print(p)
    print(f"brain check: {'OK' if not problems else f'{len(problems)} problem(s)'}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
