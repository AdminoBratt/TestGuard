"""Leftovers the project rules forbid in code: stray to-do markers and malformed shortcut comments.

Ponytail marks a known limit as `shortcut: <the limit>, <when to upgrade>`; anything else is a leftover.
Markdown is skipped: notes and logs may quote these words. So are vendor/ and the eval
datasets: third-party code, kept as its authors wrote it (ADR 0018, ADR 0017).
"""

import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CODE = {".py", ".yml", ".yaml", ".sh", ".toml", ".html", ".js", ".css", ".rs", ".scm", ""}  # "" = Dockerfile etc.
MARKER = re.compile(r"\b(TODO|FIXME|XXX|HACK)\b")
SHORTCUT = re.compile(r"\bshortcut:(.*)", re.IGNORECASE)
GOOD_SHORTCUT = re.compile(r"\S[^,]*,\s*\S")  # "<limit>, <when to upgrade>"


def code_files():
    out = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=True).stdout
    for name in out.splitlines():
        path = ROOT / name
        if (
            path.suffix in CODE
            and path.name != Path(__file__).name
            and not name.startswith(("vendor/", "tests/dataset/", "tests/dataset-python/", "tests/dataset-python-heldout/"))
            and path.is_file()
        ):
            yield path


def problems():
    for path in code_files():
        for n, line in enumerate(path.read_text(encoding="utf-8", errors="ignore").splitlines(), 1):
            where = f"{path.relative_to(ROOT)}:{n}"
            if m := MARKER.search(line):
                yield f"{where}: stray '{m.group(1)}' marker, fix it or write a 'shortcut: <limit>, <when to upgrade>' comment"
            if (m := SHORTCUT.search(line)) and not GOOD_SHORTCUT.search(m.group(1)):
                yield f"{where}: shortcut comment must read 'shortcut: <the limit>, <when to upgrade>'"


def test_no_leftovers():
    assert list(problems()) == []


def test_patterns():
    assert GOOD_SHORTCUT.search(" no retries, add them when runs get flaky")
    assert not GOOD_SHORTCUT.search(" no retries; add later")
    assert not GOOD_SHORTCUT.search(" ")
    assert MARKER.search("# FIXME later") and not MARKER.search("todos = []")
