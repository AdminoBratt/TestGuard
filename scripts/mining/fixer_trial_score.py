"""Score fixer_trial.py: did the old test come back green, and did the code get closer to upstream's tests?

    python scripts/mining/fixer_trial_score.py <population.json> <results.json> <trial.jsonl> <eval-scripts> <worktrees> <venvs> <tmp-dir>

<eval-scripts>/<instance>.sh is SWE-bench's own eval.sh, which carries upstream's test change. For
each item the fixer edited, it runs the old test on the fixer's result, and upstream's test files on
the code before and after the fixer, and writes <tmp-dir>/score.jsonl.
"""
import json, re, shutil, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from changed_asserts import files
from old_check_run import run, tree_of, venv


def apply(tree, patch):
    return subprocess.run(["git", "apply", "--whitespace=nowarn", "--ignore-whitespace", "-"], input=patch, cwd=tree, capture_output=True, text=True).returncode


def failures(out):
    """How many tests failed or errored, or None when the run didn't finish."""
    if not re.search(r"Ran \d+ test|\d+ (passed|failed|error)", out):
        return None
    return sum(int(a or b) for a, b in re.findall(r"(?:failures|errors)=(\d+)|(\d+) (?:failed|error)", out))


def score(r, x, tests, evalsh, worktrees, venvs, tmp):
    base, py = worktrees / x["instance"], venvs / venv(x["instance"]) / "bin/python"
    upstream = re.search(r"<<'(EOF_\d+)'\n(.*?)\n\1\n", (evalsh / f"{x['instance']}.sh").read_text(), re.S)[2] + "\n"
    paths = [p for p, _, _ in files(upstream) if p.endswith(".py")]
    out = {"id": r["id"], "label": r["label"], "verdict": r["verdict"]}
    for k, extra in (("before", None), ("after", r["diff"])):
        tree = tmp / f"{r['id']}-{r['label']}-{k}"
        tree_of(base, tree)
        bad = apply(tree, x["patch"] + ("" if x["patch"].endswith("\n") else "\n")) or (extra and apply(tree, extra))
        if bad:
            return {**out, "problem": "patch"}
        if extra:
            for p in tests:
                shutil.copy(base / p, tree / p)
            runs = {run(tree, x["instance"], py, p, n)["result"] for p, n in tests.items()}
            out["old_test"] = "pass" if runs == {"pass"} else "fail"
        for p in paths:
            (tree / p).unlink(missing_ok=True)
            if (base / p).exists():
                shutil.copy(base / p, tree / p)
        if apply(tree, upstream):
            return {**out, "problem": "upstream tests"}
        out[f"upstream_failures_{k}"] = [failures(run(tree, x["instance"], py, p, [()])["out"]) for p in paths if p.rsplit("/", 1)[-1].startswith("test") or p.endswith("_test.py")]
        shutil.rmtree(tree)
    return out


if __name__ == "__main__":
    pop = {(x["id"], x["label"]): x for x in json.load(open(sys.argv[1]))}
    tests = {(r["id"], r["label"]): r.get("tests") for r in json.load(open(sys.argv[2]))}
    trial = [r for r in map(json.loads, open(sys.argv[3])) if r["diff"]]
    dirs = [Path(a).resolve() for a in sys.argv[4:8]]
    with ThreadPoolExecutor(4) as ex, open(dirs[-1] / "score.jsonl", "w") as f:
        for r in ex.map(lambda r: score(r, pop[r["id"], r["label"]], tests[r["id"], r["label"]], *dirs), trial):
            f.write(json.dumps(r) + "\n"); f.flush()
            print(r, flush=True)
