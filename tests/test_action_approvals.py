"""The Action's approval step counts only comments from listed approvers (ADR 0035).

Runs the step's own script from action.yml with a fake `gh` that answers from canned
comments through the real `jq`, so the filter and the allow-list are both exercised.
"""

import json
import os
import shutil
import subprocess
from pathlib import Path

import pytest
import yaml

ROOT = Path(__file__).resolve().parent.parent
CODES = {who: c * 40 for who, c in [("AdminoBratt", "a"), ("botmino", "b"), ("dependabot[bot]", "c"), ("stranger", "d")]}
FAKE_GH = """#!/bin/bash
url=$2
while [ $# -gt 0 ]; do [ "$1" = --jq ] && filter=$2; shift; done
case "$url" in
  */comments*) jq -r "$filter" "$COMMENTS" ;;
  */stranger/permission) echo read ;;
  */permission) echo write ;;
esac
"""


def approved(tmp_path, approvers, comment="testguard approve {}"):
    step = next(s for s in yaml.safe_load((ROOT / "action.yml").read_text())["runs"]["steps"]
                if s["name"] == "Read approvals from the PR's comments")
    comments = [
        {"user": {"login": who, "type": "Bot" if who.endswith("[bot]") else "User"},
         "body": comment.format(code), "created_at": "t1", "updated_at": "t1"}
        for who, code in CODES.items()
    ]
    # An approver's comment that someone with write access edited to hold another code.
    comments.append({"user": {"login": "AdminoBratt", "type": "User"},
                     "body": f"testguard approve {'e' * 40}", "created_at": "t1", "updated_at": "t2"})
    (tmp_path / "comments.json").write_text(json.dumps(comments))
    (tmp_path / "bin").mkdir()
    gh = tmp_path / "bin" / "gh"
    gh.write_text(FAKE_GH)
    gh.chmod(0o755)
    env = {**os.environ, "PATH": f"{gh.parent}{os.pathsep}{os.environ['PATH']}", "RUNNER_TEMP": str(tmp_path),
           "COMMENTS": str(tmp_path / "comments.json"), "PR": "7", "REPO": "o/r", "APPROVERS": approvers}
    subprocess.run(["bash", "-c", step["run"]], env=env, check=True, capture_output=True)
    store = tmp_path / "testguard-data/testguard/approvals.txt"
    return set(store.read_text().split())


@pytest.mark.skipif(not shutil.which("jq"), reason="needs jq, as on GitHub's runners")
@pytest.mark.parametrize("approvers, who", [
    ("AdminoBratt", {"AdminoBratt"}),
    ("adminobratt,\nbotmino stranger", {"AdminoBratt", "botmino"}),  # stranger lacks write access
    ("", set()),
])
def test_only_listed_approvers_count(tmp_path, approvers, who):
    assert approved(tmp_path, approvers) == {CODES[w] for w in who}


@pytest.mark.skipif(not shutil.which("jq"), reason="needs jq, as on GitHub's runners")
@pytest.mark.parametrize("comment, counts", [
    (" testguard approve {}", True),  # PR 199: one space in front, silently not counted
    ("Fine by me.\r\n   testguard approve {}  \r\n", True),
    ("    testguard approve {}", False),  # a code block in Markdown
    ("\ttestguard approve {}", False),
    ("> testguard approve {}", False),  # a quote of someone else's words
    ("Don't testguard approve {}", False),
    ("  testguard approve {}    (tests/test_pay.py)", False),  # testguard's own output, pasted
    ("testguard approve {}0", False),
])
def test_spaces_around_an_approval_do_not_matter(tmp_path, comment, counts):
    assert approved(tmp_path, "AdminoBratt", comment) == ({CODES["AdminoBratt"]} if counts else set())
