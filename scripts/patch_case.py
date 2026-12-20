"""Cut one agent patch into a Python eval case: tests/dataset-python/<label>/<case>/{before,after}.

    python scripts/patch_case.py <clone> <base-commit> <patch-file> <case-dir>

`before/` is the base commit, `after/` the base with the patch applied. A case keeps only the
patched files that testguard reads for Python: test files (`test_*.py`, `*_test.py`, `tests.py`) and
`conftest.py`. Source files and anything else the patch touched are left out (ADR 0017's
rule for Go cases), so check that `testguard check` on the full clone gives the same verdict.
"""
import subprocess
import sys
import tempfile
from pathlib import Path

MAX_BYTES = 100_000


def git(repo: Path, *args: str, stdin: bytes | None = None) -> bytes:
    return subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True, input=stdin).stdout


def wanted(path: str) -> bool:
    name = path.rsplit("/", 1)[-1]
    return name in ("conftest.py", "tests.py") or (name.endswith(".py") and (name.startswith("test_") or name.endswith("_test.py")))


def main() -> None:
    clone, base, patch, case = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]).read_bytes(), Path(sys.argv[4])
    numstat = git(clone, "apply", "--numstat", "-z", "-", stdin=patch).decode().split("\0")
    paths = sorted(p for p in (line.split("\t")[-1] for line in numstat if line) if wanted(p))
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp) / "work"
        git(clone, "worktree", "add", "--detach", str(work), base)
        try:
            git(work, "apply", "-", stdin=patch)
            for path in paths:
                for side, data in (("before", _show(clone, base, path)), ("after", _read(work / path))):
                    if data is None:
                        continue
                    if len(data) > MAX_BYTES:
                        sys.exit(f"{path} is over {MAX_BYTES} bytes: pick another case")
                    out = case / side / path
                    out.parent.mkdir(parents=True, exist_ok=True)
                    out.write_bytes(data)
        finally:
            git(clone, "worktree", "remove", "--force", str(work))
    print("\n".join(paths))


def _show(clone: Path, rev: str, path: str) -> bytes | None:
    try:
        return git(clone, "show", f"{rev}:{path}")
    except subprocess.CalledProcessError:
        return None


def _read(path: Path) -> bytes | None:
    return path.read_bytes() if path.exists() else None


if __name__ == "__main__":
    main()
