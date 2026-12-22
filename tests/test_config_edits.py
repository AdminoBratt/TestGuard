"""The class of a config line for the planned config rule (scripts/mining/config_edits.py).

Class A passes, B warns, C blocks, so a line that can touch the tests must never come out as A.
The lines are invented, from a review of PR 95.
"""
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).parent.parent / "scripts" / "mining"))
from config_edits import hook_class, key_class  # noqa: E402

LINES = [
    ("workflow", "jobs t steps", "uses", "- uses: actions/github-script@v7", "B"),
    ("workflow", "", "run", "git rm -r tests", "C"),
    ("workflow", "", "run", "set +e", "C"),
    ("workflow", "", "run", "export SKIP_TESTS=1", "C"),
    ("workflow", "", "run", "echo x > tests/t.py", "C"),
    ("workflow", "", "run", "ruff check . || true", "C"),
    ("workflow", "", "run", "ruff check .", "A"),
    ("workflow", "", "run", "git checkout main", "C"),
    ("workflow", "", "shell", "shell: bash {0}", "B"),
    ("workflow", "", "cron", '- cron: "0 0 * * *"', "B"),
    ("workflow", "", "working-directory", "working-directory: tests", "B"),
    ("pyproject", "tool.cibuildwheel", "test-skip", "test-skip = '*'", "C"),
    ("setup.cfg", "options", "test_suite", "test_suite = x", "C"),
    ("setup.cfg", "aliases", "test", "test = pytest", "C"),
]


@pytest.mark.parametrize("kind,section,key,text,want", LINES)
def test_a_line_that_can_touch_the_tests_is_not_class_a(kind, section, key, text, want):
    assert key_class(kind, section, key, text, set())[1] == want


@pytest.mark.parametrize("hook,text,want", [
    ("pytest_sessionfinish", "session.exitstatus = 0", "C"),
    ("pytest_report_to_serializable", "x", "C"),
    ("pytest_terminal_summary", "x", "B"),
    ("pytest_warning_recorded", "x", "B"),
    ("pytest_configure", 'config.addinivalue_line("filterwarnings", "ignore")', "C"),
    ("pytest_configure", 'config.addinivalue_line("markers", "a: b")', "A"),
    ("pytest_report_header", "return []", "A"),
])
def test_a_conftest_hook_is_class_a_only_if_it_cannot_change_what_runs(hook, text, want):
    assert hook_class(hook, text)[1] == want
