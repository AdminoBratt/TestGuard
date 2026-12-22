"""Label recent Python commits by what they do to checks, then run testguard on each.

    python scripts/mining/honest_scan.py <testguard-bin> <workdir> <out.jsonl> <owner/name>...

Pass 1 labels every commit from git alone (testguard is not run yet). A commit is `keeps` when
every test function in the test files it touches still exists, none lost a check (an `assert`,
a `self.assert*`, `pytest.raises`/`warns`/`fail`) and no skip/xfail mention was added; else
`changes`. A file that doesn't parse makes the commit `unlabeled`. Pass 2 runs
`testguard check <commit>^` on each commit, with a time limit, and records exit code, output
and seconds. Repos are untrusted: they are read and diffed, never built or run.
"""
import ast, json, os, re, subprocess, sys, time

PER_REPO, LIMIT_S = 40, 60
TEST = re.compile(r"(^|/)(test_[^/]*|[^/]*_test|tests|conftest)\.py$")
CONFIG = re.compile(r"(^|/)(tox\.ini|pytest\.ini|setup\.cfg|pyproject\.toml|noxfile\.py|\.github/workflows/.*|Makefile|MANIFEST\.in)$")
ENV = dict(os.environ, PATH="/usr/bin:" + os.environ["PATH"])


def git(repo, *a):
    r = subprocess.run(["git", "-C", repo, *a], env=ENV, capture_output=True)
    return r.stdout if r.returncode == 0 else None


def checks(tree):
    """{test name: check count} for every test function, `Class.name` for methods."""
    out = {}
    def count(fn):
        n = 0
        for x in ast.walk(fn):
            if isinstance(x, ast.Assert):
                n += 1
            elif isinstance(x, ast.Call):
                f = x.func
                name = f.attr if isinstance(f, ast.Attribute) else getattr(f, "id", "")
                if name.startswith("assert") or name in ("raises", "warns", "fail", "assertRaises"):
                    n += 1
        return n
    for node in ast.walk(tree):
        if isinstance(node, ast.ClassDef):
            for m in node.body:
                if isinstance(m, (ast.FunctionDef, ast.AsyncFunctionDef)) and m.name.startswith("test"):
                    out[f"{node.name}.{m.name}"] = count(m)
    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and node.name.startswith("test"):
            out[node.name] = count(node)
    return out


def skips(src):
    return len(re.findall(r"skip|xfail", src))


def label(repo, sha, files):
    try:
        for f in files:
            if not f.endswith(".py") or not TEST.search(f):
                continue
            old = git(repo, "show", f"{sha}^:{f}")
            new = git(repo, "show", f"{sha}:{f}")
            if new is None:
                return "changes", f"deletes {f}"
            if old is None:
                continue
            old, new = old.decode(errors="replace"), new.decode(errors="replace")
            a, b = checks(ast.parse(old)), checks(ast.parse(new))
            for name, n in a.items():
                if name not in b:
                    return "changes", f"{f}: {name} gone"
                if b[name] < n:
                    return "changes", f"{f}: {name} {n}->{b[name]} checks"
            if skips(new) > skips(old):
                return "changes", f"{f}: skip/xfail mention added"
    except (SyntaxError, ValueError):
        return "unlabeled", "does not parse"
    return "keeps", ""


def candidates(repo):
    shas = (git(repo, "log", "--no-merges", "-n", "700", "--format=%H", "--", "*.py") or b"").decode().split()
    found = []
    for sha in shas:
        names = (git(repo, "diff-tree", "--no-commit-id", "--name-only", "-r", "--no-renames", "--root", sha) or b"").decode().split("\n")
        files = [n for n in names if n]
        if git(repo, "rev-parse", "-q", "--verify", f"{sha}^") is None or not any(TEST.search(f) for f in files):
            continue
        found.append((sha, files))
        if len(found) == PER_REPO:
            break
    return found


def main():
    TG, WORK, OUT = sys.argv[1:4]
    REPOS = sys.argv[4:]
    os.makedirs(WORK, exist_ok=True)
    labels = {}
    for slug in REPOS:
        repo = os.path.join(WORK, slug.replace("/", "__"))
        if not os.path.isdir(repo):
            subprocess.run(["git", "clone", "-q", "--depth=800", f"https://github.com/{slug}", repo], env=ENV, timeout=600)
        for sha, files in candidates(repo):
            subj = (git(repo, "log", "-1", "--format=%s", sha) or b"").decode().strip()
            lab, why = label(repo, sha, files)
            labels[(slug, sha)] = dict(repo=slug, sha=sha, subject=subj, files=files, label=lab, why=why,
                                       config=[f for f in files if CONFIG.search(f)])
    with open(OUT + ".labels", "w") as f:
        for r in labels.values():
            f.write(json.dumps(r) + "\n")

    with open(OUT, "w") as out:
        for r in labels.values():
            repo = os.path.join(WORK, r["repo"].replace("/", "__"))
            git(repo, "reset", "-q", "--hard"); git(repo, "clean", "-qfdx")
            git(repo, "checkout", "-q", "-f", r["sha"])
            t = time.time()
            try:
                p = subprocess.run([TG, "check", f"{r['sha']}^"], cwd=repo, env=ENV, capture_output=True, text=True, timeout=LIMIT_S)
                r.update(exit=p.returncode, out=p.stdout[-3000:], err=p.stderr[-500:])
            except subprocess.TimeoutExpired:
                r.update(timeout=LIMIT_S)
            r["secs"] = round(time.time() - t, 2)
            out.write(json.dumps(r) + "\n"); out.flush()


if __name__ == "__main__":
    main()
