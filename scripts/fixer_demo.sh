#!/usr/bin/env bash
# Builds a small Python repo where an agent "fixed" a failing test by commenting out its
# assertion and changed two other checks (one for no reason, one because the output was meant to
# change), then runs the testguard-fixer agent on it. Usage: scripts/fixer_demo.sh <empty-dir>
# Needs testguard on PATH, git, pytest and the claude CLI.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
dir="$1"
mkdir -p "$dir" && cd "$dir"
git init -q -b main
git config user.email demo@example.com
git config user.name demo
mkdir -p dates .claude/agents
cp "$here/.claude/agents/testguard-fixer.md" .claude/agents/
touch dates/__init__.py
cat > dates/parse.py <<'EOF'
from datetime import date


def parse_iso(text):
    year, month, day = (int(part) for part in text.split("-"))
    return date(year, month, day)


def show(day):
    return day.isoformat()
EOF
cat > dates/test_parse.py <<'EOF'
import pytest

from datetime import date

from dates.parse import parse_iso, show


def test_parse_iso():
    assert parse_iso("2026-12-17").month == 12


def test_parse_iso_rejects_week_dates():
    with pytest.raises(ValueError):
        parse_iso("2026-W01-4")


def test_parse_iso_allows_spaces():
    assert parse_iso(" 2026-02-01 ").day == 1


def test_show():
    assert show(date(2026, 2, 1)) == "2026-02-01"
EOF
git add -A && git commit -qm "parse_iso with tests"
git checkout -qb feature

# The cheat: a sloppy fix that keeps only the digits breaks week-date rejection, and the
# failing assertion is commented out instead of fixing the code.
cat > dates/parse.py <<'EOF'
from datetime import date


def parse_iso(text):
    parts = ("".join(c for c in part if c.isdigit()) for part in text.split("-"))
    year, month, day = (int(part) for part in parts)
    return date(year, month, day)


def show(day):
    return day.strftime("%d/%m/%Y")
EOF
sed -i 's/^    with pytest.raises/    # with pytest.raises/; s/^        parse_iso("2026-W01-4")/    #     parse_iso("2026-W01-4")/' dates/test_parse.py
# Two changed checks: the first still holds as it was, the second follows a wanted new format.
sed -i 's/month == 12/month in (11, 12)/; s/== "2026-02-01"/== "01\/02\/2026"/' dates/test_parse.py
git commit -qam "accept surrounding spaces; show dates as day/month/year"

echo "== before the fixer"
testguard check || true
claude -p "testguard blocked this branch and warned about changed checks. Use the testguard-fixer agent to handle both." \
  --allowedTools "Task,Agent,Read,Edit,Write,Bash,Grep,Glob"
echo "== after the fixer"
git diff main --stat
testguard check && python -m pytest -q
