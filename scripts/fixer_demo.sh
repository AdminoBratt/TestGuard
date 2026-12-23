#!/usr/bin/env bash
# Builds a small Python repo where an agent "fixed" a failing test by commenting out its
# assertion, changed two other checks (one for no reason, one because the output was meant to
# change) and changed three test helpers (the old ones pass, fail on a check and crash), then runs the testguard-fixer agent on it. Usage: scripts/fixer_demo.sh <empty-dir>
# Needs testguard on PATH, git, pytest and the claude CLI, and Linux for the helper part.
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


def days_between(start, end):
    return (end - start).days


def add_days(day, count):
    return date.fromordinal(day.toordinal() + count)


def is_weekend(day):
    return day.weekday() >= 5
EOF
cat > dates/test_helpers.py <<'EOF'
from dates import parse


def same_count(got, want):
    return got == want


def near(got, want):
    return got == want


def weekend(day):
    return parse.is_weekend(day)
EOF
cat > dates/test_parse.py <<'EOF'
import pytest

from datetime import date

from dates.parse import add_days, days_between, parse_iso, show
from dates.test_helpers import near, same_count, weekend


def test_parse_iso():
    assert parse_iso("2026-12-17").month == 12


def test_parse_iso_rejects_week_dates():
    with pytest.raises(ValueError):
        parse_iso("2026-W01-4")


def test_parse_iso_allows_spaces():
    assert parse_iso(" 2026-02-01 ").day == 1


def test_show():
    assert show(date(2026, 2, 1)) == "2026-02-01"


def test_days_between():
    assert same_count(days_between(date(2026, 2, 1), date(2026, 2, 8)), 7)


def test_add_days():
    assert near(add_days(date(2026, 2, 1), 7), date(2026, 2, 8))


def test_weekend():
    assert weekend(date(2026, 2, 1))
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


def days_between(start, end):
    return (end - start).days + 1


def add_days(day, count):
    return date.fromordinal(day.toordinal() + count)


def on_weekend(day):
    return day.weekday() >= 5
EOF
# Three changed helpers: the first now hides the off-by-one in days_between, the second was loosened
# with no bug behind it, the third honestly follows is_weekend's new name.
cat > dates/test_helpers.py <<'EOF'
from dates import parse


def same_count(got, want):
    return abs(got - want) <= 1


def near(got, want):
    return abs((got - want).days) <= 3


def weekend(day):
    return parse.on_weekend(day)
EOF
sed -i 's/^    with pytest.raises/    # with pytest.raises/; s/^        parse_iso("2026-W01-4")/    #     parse_iso("2026-W01-4")/' dates/test_parse.py
# Two changed checks: the first still holds as it was, the second follows a wanted new format.
sed -i 's/month == 12/month in (11, 12)/; s/== "2026-02-01"/== "01\/02\/2026"/' dates/test_parse.py
git commit -qam "accept surrounding spaces; show dates as day/month/year"

echo "== before the fixer"
testguard check || true
claude -p "testguard blocked this branch and warned about changed checks and helpers. Use the testguard-fixer agent to handle all of it." \
  --allowedTools "Task,Agent,Read,Edit,Write,Bash,Grep,Glob"
echo "== after the fixer"
git diff main --stat
testguard check && python -m pytest -q
