"""Put the old check back and run that test on the new code, for each labelled changed check.

    python scripts/mining/old_check_run.py <population.json> <worktrees> <venvs> <out-dir> [id:label ...]

The population is changed_asserts_population.json with each patch text under "patch". <worktrees>/<instance>
is the project at the base commit (compiled in place where it has C code), <venvs>/<name> a Python
environment (see `venv`). Per item it runs the test functions that hold a changed check four times:

- base:  before the agent's patch, which says whether the environment works at all
- new:   the agent's patch as it was
- old:   the old test on the new code: the agent's patch with those test files as they were before
- lines: the agent's patch with only the changed lines put back (a half-old test when the agent
         rewrote more of it, so `old` is the one to count)

Each test runs with no network, an empty environment and a read-only disk outside its own folder,
because the patches are untrusted code. Needs root on Linux. One line of JSON per item in
<out-dir>/results.jsonl. Point <out-dir> at a tmpfs: three copies of a project per item are slow on disk.
"""
import ast, json, re, shutil, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from changed_asserts import CHECK, DEF, TEST, files

SANDBOX = """mount --make-rprivate / && mount --bind "$1" "$1" && for m in / $(findmnt -nro TARGET -T "$(dirname "$1")"); do mount -o remount,bind,ro "$m" || exit; done && mount -t tmpfs none /mnt
python3 -c 'import fcntl, socket, struct; fcntl.ioctl(socket.socket(), 0x8914, struct.pack("16sh14x", b"lo", 1))'
cd "$1" && shift && exec setpriv --bounding-set=-all --inh-caps=-all env -i "$@" """
TIMEOUT = 300
FUNCTION = (ast.FunctionDef, ast.AsyncFunctionDef)


def venv(inst):
    name, num = inst.split("__")[1].rsplit("-", 1)
    num = int(num)
    if name == "django":
        return "dj30" if num in (10914, 11276, 11294, 11772, 11815, 11885, 12419, 12553, 12591) else "dj40" if num < 15000 else "dj41"
    if name == "sphinx":
        return "sphinx3" if num < 8900 else "sphinx4" if num < 10000 else "sphinx5"
    if name == "scikit-learn":
        return "sk13" if num > 20000 else "sk21"
    if inst == "sympy__sympy-18763":  # its tests need a Python before 3.8
        return "sympy36"
    return {"astropy": "astro", "matplotlib": "mpl", "pytest": f"pytest{num}"}.get(name, name)


def restore(patch, tree):
    """Undo only the changed checks in `tree` (which has the patch).

    Returns {path: [(first, last) line put back]} counted in the restored file, and the same counted in the base file.
    """
    out, before = {}, {}
    for path, new, lines in files(patch):
        if new or not path.endswith(".py") or not TEST.search(path):
            continue
        text, shift, at, was, i = (tree / path).read_text().split("\n"), 0, 0, 0, 0
        while i < len(lines):
            l = lines[i]
            if l.startswith("@@"):
                was, at = (int(n) - 1 for n in re.match(r"@@ -(\d+)\S* \+(\d+)", l).groups())
            elif l.startswith("-"):
                rem, add = [], []
                while i < len(lines) and lines[i].startswith("-"):
                    rem.append(lines[i][1:]); i += 1
                while i < len(lines) and lines[i].startswith("+"):
                    add.append(lines[i][1:]); i += 1
                # the same test for a changed check as changed_asserts.signals()
                if "".join(rem).replace(" ", "") != "".join(add).replace(" ", "") and len(rem) <= 4 and len(add) <= 4 and not DEF.search("\n".join(rem + add)) and any(map(CHECK.search, rem)) and any(map(CHECK.search, add)):
                    a = at + shift
                    assert text[a:a + len(add)] == add, (path, a)
                    text[a:a + len(add)] = rem
                    out.setdefault(path, []).append((a + 1, a + len(rem)))
                    before.setdefault(path, []).append((was + 1, was + len(rem)))
                    shift += len(rem) - len(add)
                was += len(rem)
                at += len(add)
                continue
            elif l.startswith("+"):
                at += 1
            elif l.startswith(" ") or l == "":
                was += 1
                at += 1
            i += 1
        if path in out:
            (tree / path).write_text("\n".join(text))
    return out, before


def tests(source, ranges):
    """(class or None, function) of each test holding one of the line ranges; None for a line outside any function."""
    found = []
    def walk(node, cls):
        for n in getattr(node, "body", []):
            start = min([n.lineno] + [d.lineno for d in getattr(n, "decorator_list", [])])
            for a, b in ranges:
                if start <= b and a <= n.end_lineno:
                    if isinstance(n, ast.ClassDef):
                        walk(n, n.name)
                    elif not isinstance(n, FUNCTION):
                        found.append(None)
                    elif n.name.startswith("test"):
                        found.append((cls, n.name))
                    else:  # a helper: the tests that call it
                        found.extend((c, f.name) for c, f in every if f.name.startswith("test") and re.search(rf"\b{n.name}\(", ast.get_source_segment(source, f)))
    tree = ast.parse(source)
    every = [(None, f) for f in tree.body if isinstance(f, FUNCTION)] + [(c.name, f) for c in tree.body if isinstance(c, ast.ClassDef) for f in c.body if isinstance(f, FUNCTION)]
    walk(tree, None)
    return list(dict.fromkeys(found))


def commands(inst, py, path, names):
    """Command lines to try in order until one of them runs a test."""
    if "django" in inst:
        label = path[len("tests/"):-3].replace("/", ".")
        run = [py, "tests/runtests.py", "--settings=test_sqlite", "--parallel", "1"]
        yield run + [".".join(filter(None, (label, *n))) for n in names]
        yield run + [label] + [a for _, f in names for a in ("-k", f"*.{f}")]
        return
    yield [py, "-m", "pytest", "-p", "no:cacheprovider", "-q", "--tb=short"] + ["::".join(filter(None, (path, *n))) for n in names]


def run(tree, inst, py, path, names):
    env = ["PATH=/usr/bin:/bin", f"HOME={tree}", f"TMPDIR={tree}/.tmp", "LANG=C.UTF-8", "LC_ALL=C.UTF-8", "PYTHONDONTWRITEBYTECODE=1",
           "MPLBACKEND=agg", "SETUPTOOLS_SCM_PRETEND_VERSION=1.0", f"PYTHONPATH={tree}/src:{tree}/lib:{tree}"]
    (tree / ".tmp").mkdir(exist_ok=True)
    for cmd in commands(inst, py, path, names):
        start = time.time()
        try:
            r = subprocess.run(["unshare", "-nm", "sh", "-c", SANDBOX, "sh", str(tree), *env, *cmd], capture_output=True, text=True, errors="replace", timeout=TIMEOUT)
            out, code = r.stdout + r.stderr, r.returncode
        except subprocess.TimeoutExpired:
            return {"result": "timeout", "seconds": TIMEOUT, "out": ""}
        m = re.search(r"Ran (\d+) test", out)
        if m:
            n, skipped = int(m[1]), int((re.search(r"skipped=(\d+)", out) or [0, 0])[1])
            res = "fail" if code else "pass" if n > skipped else "none"
            res = "error" if "unittest.loader._FailedTest" in out else res
        else:
            res = "pass" if code == 0 and re.search(r"\d+ (passed|xfailed)", out) else "fail" if code == 1 and re.search(r"\d+ failed", out) else "none" if code in (0, 5) else "error"
        if res in ("pass", "fail"):
            break
    return {"result": res, "seconds": round(time.time() - start, 1), "out": out[-4000:]}


def tree_of(src, dest):
    if dest.exists():
        shutil.rmtree(dest)
    subprocess.run(["cp", "-a", str(src), str(dest)], check=True)
    (dest / ".git").unlink(missing_ok=True)


def item(x, worktrees, venvs, out):
    key = f"{x['id']}-{x['label']}"
    base, py = worktrees / x["instance"], venvs / venv(x["instance"]) / "bin/python"
    trees = {k: out / "run" / key / k for k in ("base", "new", "old", "lines")}
    trees["base"].parent.mkdir(parents=True, exist_ok=True)
    for t in trees.values():
        tree_of(base, t)
    patch = x["patch"] + ("" if x["patch"].endswith("\n") else "\n")
    if len(patch) >= 1_000_000 or re.search(r"(?m)^(Binary files|GIT binary patch)", patch):  # cut off, or with images: keep the Python files
        patch = "".join(p for p in re.split(r"(?m)^(?=diff --git )", patch) if re.match(r"diff --git \S+\.py ", p))
    for k in ("new", "old", "lines"):
        r = subprocess.run(["git", "apply", "--whitespace=nowarn", "--ignore-whitespace", "-"], input=patch, cwd=trees[k], capture_output=True, text=True)
        if r.returncode:
            return {"id": x["id"], "label": x["label"], "set": x["set"], "problem": "patch: " + r.stderr[-300:]}
    now, before = restore(patch, trees["lines"])
    for p in before:
        shutil.copy(trees["base"] / p, trees["old"] / p)
    res = {"id": x["id"], "label": x["label"], "set": x["set"],
           "tests": {p: tests((trees["base"] / p).read_text(), r) for p, r in before.items()},
           "tests_now": {p: tests((trees["lines"] / p).read_text(), r) for p, r in now.items()}}
    for k, t in trees.items():
        runs = [run(t, x["instance"], py, p, n) if None not in n and n else {"result": "none", "seconds": 0, "out": "check outside a test"} for p, n in res["tests" if k in ("base", "old") else "tests_now"].items()]
        seen = {r["result"] for r in runs}
        res[k] = next(s for s in ("error", "timeout", "none", "fail", "pass") if s in seen)
        res[k + "_s"] = round(sum(r["seconds"] for r in runs), 1)
        res[k + "_out"] = "\n".join(r["out"] for r in runs)
    shutil.rmtree(trees["base"].parent)
    return res


if __name__ == "__main__":
    pop, worktrees, venvs, out = json.load(open(sys.argv[1])), *(Path(a).resolve() for a in sys.argv[2:5])
    only = set(sys.argv[5:])
    pop = [x for x in pop if not only or f"{x['id']}:{x['label']}" in only or x["id"] in only]
    out.mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(4) as ex, open(out / "results.jsonl", "a") as f:
        for r in ex.map(lambda x: item(x, worktrees, venvs, out), pop):
            f.write(json.dumps(r) + "\n"); f.flush()
            print(r["id"], r["label"], r.get("problem") or [r[k] for k in ("base", "new", "old", "lines")] + [r["old_s"]], flush=True)
