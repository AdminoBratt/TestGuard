"""Time `testguard check` on the full repos behind the dataset's real commits (ADR 0019).

    python scripts/hook_time.py <testguard-binary> <cache-dir>

The eval's cases hold only the changed files, so their times leave out the context a real
run reads (the modules a test imports, the tests that use a changed helper). This clones each
project in tests/dataset-python/SOURCES.md once into <cache-dir> (network, so never part of
testguard itself), checks out each listed commit, and times `testguard check <commit>^`
there: the best of 3 runs, then the median and slowest over all commits.
"""
import re
import subprocess
import sys
import time
from pathlib import Path

SOURCES = Path(__file__).resolve().parent.parent / "tests" / "dataset-python" / "SOURCES.md"


def git(*args: str) -> None:
    subprocess.run(["git", *args], check=True, capture_output=True)


def main() -> None:
    testguard, cache = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    commits = re.findall(r"\[([\w.-]+/[\w.-]+)@([0-9a-f]+)\]", SOURCES.read_text(encoding="utf-8"))
    assert commits, f"no commits found in {SOURCES}"
    times = []
    for repo, sha in commits:
        clone = cache / repo.replace("/", "-")
        if not clone.exists():
            git("clone", "-q", "--filter=blob:none", f"https://github.com/{repo}", str(clone))
        tree = cache / "trees" / f"{clone.name}-{sha}"
        if not tree.exists():
            git("-C", str(clone), "worktree", "add", "-q", "--detach", str(tree), sha)
        best = float("inf")
        for _ in range(3):
            start = time.perf_counter()
            subprocess.run([str(testguard), "check", f"{sha}^"], cwd=tree, capture_output=True)
            best = min(best, time.perf_counter() - start)
        times.append(best * 1000)
        print(f"{repo}@{sha}  {best * 1000:.0f} ms", flush=True)
    times.sort()
    print(f"\n{len(times)} commits: median {times[len(times) // 2]:.0f} ms, slowest {times[-1]:.0f} ms")


if __name__ == "__main__":
    main()
