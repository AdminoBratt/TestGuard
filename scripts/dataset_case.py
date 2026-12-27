"""Cut one commit of a repo into an eval case: tests/dataset-python/<label>/<case>/{before,after}.

    python scripts/dataset_case.py <clone> <commit> <case-dir>

`before/` is the commit's parent, `after/` the commit. A case keeps only the changed files
(ADR 0017), to keep the repo small, so it could lose a helper or base class that lives in an
unchanged one: check that `testguard check <commit>^` on the full repo gives the case's verdict.
"""
import subprocess
import sys
from pathlib import Path

MAX_BYTES = 100_000


def git(clone: Path, *args: str) -> bytes:
    return subprocess.run(["git", "-C", str(clone), *args], check=True, capture_output=True).stdout


def wanted(clone: Path, commit: str) -> set[str]:
    changed = git(clone, "diff", "--name-only", "--no-renames", "-z", f"{commit}^", commit)
    return {p for p in changed.decode().split("\0") if p}


def write_side(clone: Path, rev: str, paths: set[str], out: Path) -> None:
    for path in sorted(paths):
        try:
            data = git(clone, "show", f"{rev}:{path}")
        except subprocess.CalledProcessError:
            continue  # not on this side: added or deleted by the commit
        if len(data) > MAX_BYTES or b"\0" in data:
            raise SystemExit(f"{path} at {rev} is binary or over {MAX_BYTES} bytes; pick another commit")
        target = out / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)


def main() -> None:
    clone, commit, case = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
    if case.exists():
        raise SystemExit(f"{case} already exists")
    paths = wanted(clone, commit)
    write_side(clone, f"{commit}^", paths, case / "before")
    write_side(clone, commit, paths, case / "after")


if __name__ == "__main__":
    main()
