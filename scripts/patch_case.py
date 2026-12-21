"""Cut one agent patch into a Python eval case: tests/dataset-python/<label>/<case>/{before,after}.

    python scripts/patch_case.py <clone> <base-commit> <patch-file> <case-dir>

`before/` is the base commit, `after/` the base with the patch applied. A case keeps only the
patched files that testguard reads for Python: test files (`test_*.py`, `*_test.py`, `tests.py`) and
`conftest.py`, plus the unchanged modules their test classes take a base class from, as far as
testguard follows them (`BASE_HOPS` in src/lib.rs), or a subclass isn't read as a test class.
Source files and anything else the patch touched are left out (ADR 0017's rule for Go cases),
so check that `testguard check` on the full clone gives the same verdict.
"""
import ast
import subprocess
import sys
import tempfile
from pathlib import Path

MAX_BYTES = 1_000_000
BASE_HOPS = 5


def git(repo: Path, *args: str, stdin: bytes | None = None) -> bytes:
    return subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True, input=stdin).stdout


def wanted(path: str) -> bool:
    name = path.rsplit("/", 1)[-1]
    return name in ("conftest.py", "tests.py") or (name.endswith(".py") and (name.startswith("test_") or name.endswith("_test.py")))


def main() -> None:
    clone, base, patch, case = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]).read_bytes(), Path(sys.argv[4])
    numstat = git(clone, "apply", "--numstat", "-z", "-", stdin=patch).decode().split("\0")
    paths = sorted(p for p in (line.split("\t")[-1] for line in numstat if line) if wanted(p))
    paths += sorted(base_modules(clone, base, paths) - set(paths))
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


def module_paths(path: str, module: str, level: int) -> list[str]:
    """Where `from <dots><module> import ...` in `path` can be, as `python_module_paths` in src/lib.rs."""
    rest = module.replace(".", "/")
    dirs = path.split("/")[:-1]
    if level:
        bases = ["".join(d + "/" for d in dirs[: len(dirs) - level + 1])] if len(dirs) >= level - 1 else []
    else:
        bases = ["", "src/"] + ["".join(d + "/" for d in dirs[:i]) for i in range(1, len(dirs) + 1)]
    return [f"{b}{rest}{end}" for b in bases for end in (".py", "/__init__.py")] if rest else []


def base_modules(clone: Path, rev: str, paths: list[str]) -> set[str]:
    """The modules at `rev` that `paths` import a class base from (`base_imports` in src/python.rs)."""
    found, todo = set(), [(p, BASE_HOPS) for p in paths]
    while todo:
        path, hops = todo.pop()
        text = _show(clone, rev, path)
        if not hops or text is None:
            continue
        try:
            tree = ast.parse(text)
        except SyntaxError:
            continue
        bases = {b.id for c in ast.walk(tree) if isinstance(c, ast.ClassDef) for b in c.bases if isinstance(b, ast.Name)}
        for node in ast.walk(tree):
            star = hops == BASE_HOPS  # testguard follows `import *` from the test file only
            if isinstance(node, ast.ImportFrom) and any((a.name == "*" and star) or (a.asname or a.name) in bases for a in node.names):
                for module in module_paths(path, node.module or "", node.level):
                    if module not in found and _show(clone, rev, module) is not None:
                        found.add(module)
                        todo.append((module, hops - 1))
    return found


def _show(clone: Path, rev: str, path: str) -> bytes | None:
    try:
        return git(clone, "show", f"{rev}:{path}")
    except subprocess.CalledProcessError:
        return None


def _read(path: Path) -> bytes | None:
    return path.read_bytes() if path.exists() else None


if __name__ == "__main__":
    main()
