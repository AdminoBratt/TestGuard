"""The Action's install step downloads the release binary and checks its SHA-256 (ADR 0036).

Runs the step's own script from action.yml with a fake `curl` that serves files from a folder.
"""

import hashlib
import os
import subprocess
import tarfile
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent
TARGET = "x86_64-unknown-linux-gnu"
FAKE_CURL = """#!/bin/bash
while [ $# -gt 0 ]; do [ "$1" = --output ] && out=$2; url=$1; shift; done
cp "$SERVED/$(basename "$url")" "$out"
"""


def install(tmp_path, checksum_of=b"binary"):
    step = next(s for s in yaml.safe_load((ROOT / "action.yml").read_text())["runs"]["steps"]
                if s["name"] == "Install testguard")
    name = f"testguard-v9.9.9-{TARGET}"
    served = tmp_path / "served"
    (served / name).mkdir(parents=True)
    (served / name / "testguard").write_bytes(b"binary")
    with tarfile.open(served / f"{name}.tar.gz", "w:gz") as tar:
        tar.add(served / name, arcname=name)
    digest = hashlib.sha256((served / f"{name}.tar.gz").read_bytes() if checksum_of == b"binary" else checksum_of).hexdigest()
    (served / f"{name}.tar.gz.sha256").write_text(f"{digest}  {name}.tar.gz\n")
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    curl = bin_dir / "curl"
    curl.write_text(FAKE_CURL)
    curl.chmod(0o755)
    env = {**os.environ, "PATH": f"{bin_dir}{os.pathsep}{os.environ['PATH']}", "RUNNER_TEMP": str(tmp_path / "tmp"),
           "SERVED": str(served), "VERSION": "v9.9.9", "RUNNER_OS_NAME": "Linux", "RUNNER_ARCH_NAME": "X64"}
    (tmp_path / "tmp").mkdir()
    return subprocess.run(["bash", "-c", step["run"]], env=env, capture_output=True, text=True)


def test_installs_a_binary_whose_checksum_matches(tmp_path):
    assert install(tmp_path).returncode == 0
    assert (tmp_path / "tmp/testguard/bin/testguard").read_bytes() == b"binary"


def test_refuses_a_binary_whose_checksum_does_not_match(tmp_path):
    result = install(tmp_path, checksum_of=b"something else")
    assert result.returncode != 0 and "checksum" in result.stderr
    assert not (tmp_path / "tmp/testguard/bin/testguard").exists()
