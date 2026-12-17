"""Cut one commit of a Go repo into an eval case: tests/dataset/<label>/<case>/{before,after}.

    python scripts/dataset_case.py <clone> <commit> <case-dir>

`before/` is the commit's parent, `after/` the commit. A case keeps only what testguard reads
(ADR 0017): the changed files and the go.mod files. Unchanged files in the same folders are
left out to keep the repo small, so a case could lose a skip helper or suite that lives in
one: check that `testguard check <commit>^` on the full repo gives the case's verdict.
go.mod files keep only their `module` and `go` lines, so dependency scanners don't flag
someone else's dependencies.
"""
import re
import subprocess
import sys
from pathlib import Path

MAX_BYTES = 100_000


def git(clone: Path, *args: str) -> bytes:
    return subprocess.run(["git", "-C", str(clone), *args], check=True, capture_output=True).stdout


def wanted(clone: Path, commit: str) -> set[str]:
    changed = git(clone, "diff", "--name-only", "--no-renames", "-z", f"{commit}^", commit)
    paths = {p for p in changed.decode().split("\0") if p}
    tree = git(clone, "ls-tree", "-r", "--name-only", "-z", commit).decode().split("\0")
    paths.update(p for p in tree if p == "go.mod" or p.endswith("/go.mod"))
    return paths


def trim_go_mod(text: bytes) -> bytes:
    keep = [line for line in text.splitlines() if re.match(rb"\s*(module|go)\s", line)]
    return b"\n".join(keep) + b"\n"


def write_side(clone: Path, rev: str, paths: set[str], out: Path) -> None:
    for path in sorted(paths):
        try:
            data = git(clone, "show", f"{rev}:{path}")
        except subprocess.CalledProcessError:
            continue  # not on this side: added or deleted by the commit
        if len(data) > MAX_BYTES or b"\0" in data:
            raise SystemExit(f"{path} at {rev} is binary or over {MAX_BYTES} bytes; pick another commit")
        if Path(path).name == "go.mod":
            data = trim_go_mod(data)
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
