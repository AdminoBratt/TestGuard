"""Find real commits that move checks into or out of a helper, edit a helper's checks or change a
run-time case source, and run testguard on each.

    python scripts/mining/helper_commits.py <testguard-bin> <workdir> <out.jsonl> <dir>...

For every non-merge commit that touches a Python test file or conftest (newest 3000 per repo),
each test is measured at the parent and at the commit: `own` (checks in its own body) and `eff`
(own plus the checks of the helpers it calls, to depth 3, found in the changed files and the
conftest files above them). Repos are untrusted: read through `git show`, never built or run.
Features per commit: `moved_in` (own went down, eff did not: checks moved into a helper),
`moved_out` (own went up while it calls fewer helpers' checks), `eff_down` (a test lost checks
counting helpers), `helper_down` / `helper_up` (a helper's own checks changed), `helper_gutted`
(a helper that had checks has none), `param` (a parametrize source changed kind, or
`pytest_generate_tests` was edited). Then `testguard check <sha>^` with a time limit.
"""
import ast, json, os, re, subprocess, sys, time
from multiprocessing import Pool

TG, WORK, OUT, DIRS = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
PER_REPO, LIMIT_S = 1200, 60
TEST = re.compile(r"(^|/)(test_[^/]*|[^/]*_test|conftest)\.py$")
TESTDIR = re.compile(r"(^|/)(tests?|testing|tests_[^/]*|testsuite)/")


def test_code(p):
    """Test files and the helper modules next to them; a helper in the source tree is not counted."""
    return bool(TEST.search(p) or TESTDIR.search(p))
ENV = dict(os.environ, PATH="/usr/bin:" + os.environ["PATH"])


def git(repo, *a):
    r = subprocess.run(["git", "-C", repo, *a], env=ENV, capture_output=True)
    return r.stdout.decode(errors="replace") if r.returncode == 0 else None


def is_check(x):
    if isinstance(x, ast.Assert):
        return True
    if isinstance(x, ast.Call):
        f = x.func
        n = f.attr if isinstance(f, ast.Attribute) else getattr(f, "id", "")
        return n.startswith("assert") or n in ("raises", "warns", "fail", "deprecated_call")
    return False


def calls(fn):
    return {(x.func.attr if isinstance(x.func, ast.Attribute) else getattr(x.func, "id", "")) for x in ast.walk(fn) if isinstance(x, ast.Call)}


def model(srcs):
    """srcs {path: text} -> (tests {path::Class.name: (own, eff)}, helpers {path::name: own}, params {key: kind}).

    A call counts as a helper only when it resolves the way Python would in the common cases: a
    `def` of that name in the same file, or in a `conftest.py` above it. A name found only in some
    other changed file is not linked (that was 80% of the first pass's false hits).
    """
    helpers, tests, params = {}, {}, {}
    trees = {}
    for p, s in srcs.items():
        if not test_code(p):
            continue
        try:
            trees[p] = ast.parse(s)
        except (SyntaxError, ValueError):
            return None
    defs = {}  # (path, name) -> [nodes]
    for p, t in trees.items():
        for n in ast.walk(t):
            if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)) and not n.name.startswith("test"):
                defs.setdefault((p, n.name), []).append(n)
    eff = {k: max(sum(is_check(x) for x in ast.walk(n)) for n in l) for k, l in defs.items()}
    helpers = dict(eff)

    def scope(p):
        """Paths whose defs a call in `p` can reach: itself and the conftest files above it."""
        d, out = os.path.dirname(p), [p]
        while True:
            out.append(os.path.join(d, "conftest.py"))
            if not d:
                return out
            d = os.path.dirname(d)

    def reach(p, name):
        return [(q, name) for q in scope(p) if (q, name) in defs]

    for _ in range(3):
        for (p, name), l in defs.items():
            for n in l:
                e = sum(is_check(x) for x in ast.walk(n)) + sum(eff[k] for c in calls(n) if c != name for k in reach(p, c))
                eff[(p, name)] = max(eff[(p, name)], e)
    for p, t in trees.items():
        if not TEST.search(p):
            continue
        defs_here = {n: [m for l in [defs[k] for k in defs if k[1] == n and k[0] == p] for m in l] for n in {k[1] for k in defs if k[0] == p}}
        for n in ast.walk(t):
            if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)):
                for k, dec in enumerate(n.decorator_list):
                    if isinstance(dec, ast.Call) and getattr(dec.func, "attr", "") == "parametrize" and len(dec.args) >= 2:
                        a = dec.args[1]
                        params[f"{p}::{n.name}::{ast.dump(dec.args[0])[:50]}"] = type(a).__name__ + source_of(a, {k2: [(m, 0) for m in v] for k2, v in defs_here.items()}, t)
            if isinstance(n, ast.FunctionDef) and n.name == "pytest_generate_tests":
                params["pgt" + p] = ast.dump(n)

        def visit(node, prefix):
            for n in ast.iter_child_nodes(node):
                if isinstance(n, ast.ClassDef):
                    visit(n, prefix + n.name + ".")
                elif isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)) and n.name.startswith("test"):
                    own = sum(is_check(x) for x in ast.walk(n))
                    tests[p + "::" + prefix + n.name] = (own, own + sum(eff[k] for c in calls(n) for k in reach(p, c)))
        visit(t, "")
    return tests, {f"{p}::{n}": v for (p, n), v in helpers.items()}, params


def source_of(a, defs, tree):
    """What a non-literal parametrize source is made of: the dump of the function or constant it names."""
    name = a.func.id if isinstance(a, ast.Call) and isinstance(a.func, ast.Name) else a.id if isinstance(a, ast.Name) else None
    if name in defs:
        return ":" + ast.dump(defs[name][0][0])
    for n in tree.body:
        if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == name for t in n.targets) and not isinstance(n.value, (ast.List, ast.Tuple)):
            return ":" + ast.dump(n.value)
    return ""


def sources(repo, rev, files):
    srcs = {}
    for f in files:
        s = git(repo, "show", f"{rev}:{f}")
        if s is not None and len(s) < 400_000:
            srcs[f] = s
    for f in list(files):  # the conftest files above each changed file
        d = os.path.dirname(f)
        while True:
            c = os.path.join(d, "conftest.py")
            if c not in srcs:
                s = git(repo, "show", f"{rev}:{c}")
                if s is not None and len(s) < 400_000:
                    srcs[c] = s
            if not d:
                break
            d = os.path.dirname(d)
    return srcs


def features(repo, sha, files):
    a, b = model(sources(repo, sha + "^", files)), model(sources(repo, sha, files))
    if not a or not b:
        return None
    ta, ha, pa = a
    tb, hb, pb = b
    f = dict(via_helper_down=[], moved_in=[], moved_out=[], eff_down=[], helper_down=[], helper_up=[], helper_gutted=[], param=[])
    for k in ta.keys() & tb.keys():
        (o0, e0), (o1, e1) = ta[k], tb[k]
        if e1 < e0:
            f["eff_down"].append([k, e0, e1])
            if o1 >= o0:
                f["via_helper_down"].append([k, e0, e1])
        if o1 < o0 and e1 >= e0:
            f["moved_in"].append([k, o0, o1])
        if o1 > o0 and e1 <= e0 + (o1 - o0) and e1 - o1 < e0 - o0:
            f["moved_out"].append([k, o0, o1])
    for k in ha.keys() & hb.keys():
        if hb[k] < ha[k]:
            f["helper_down"].append([k, ha[k], hb[k]])
            if hb[k] == 0:
                f["helper_gutted"].append(k)
        elif hb[k] > ha[k]:
            f["helper_up"].append([k, ha[k], hb[k]])
    for k in pa.keys() & pb.keys():
        if pa[k] != pb[k]:
            f["param"].append(k[-60:])
    return {k: v for k, v in f.items() if v}


def run(d):
    repo = os.path.join(WORK, d)
    out = []
    log = git(repo, "log", "--no-merges", f"-n{PER_REPO}", "--format=%H%x09%s", "--name-only", "--", "*.py") or ""
    commits, cur = [], None
    for line in log.splitlines():
        if "\t" in line:
            cur = [line.split("\t")[0], line.split("\t", 1)[1], []]
            commits.append(cur)
        elif line and cur:
            cur[2].append(line)
    for sha, subj, files in commits:
        files = [f for f in files if f.endswith(".py")]
        if not any(test_code(f) for f in files) or len(files) > 12:
            continue
        ft = features(repo, sha, files)
        if ft:
            out.append(dict(repo=d, sha=sha, subject=subj, files=files, features=ft))
    git(repo, "reset", "-q", "--hard")
    for r in out:
        git(repo, "checkout", "-q", "-f", r["sha"])
        t = time.time()
        try:
            p = subprocess.run([TG, "check", f"{r['sha']}^"], cwd=repo, env=ENV, capture_output=True, text=True, timeout=LIMIT_S)
            r.update(exit=p.returncode, out=p.stdout[-2500:])
        except subprocess.TimeoutExpired:
            r.update(timeout=LIMIT_S)
        r["secs"] = round(time.time() - t, 2)
    return out


if __name__ == "__main__":
    with open(OUT, "w") as fo, Pool(3) as pool:
        for rows in pool.imap_unordered(run, DIRS):
            for r in rows:
                fo.write(json.dumps(r) + "\n")
            fo.flush()
            print(rows[0]["repo"] if rows else "-", len(rows), flush=True)
