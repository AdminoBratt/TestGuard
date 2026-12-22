"""Measure how Python tests check things through helpers and where parametrize values come from.

    python scripts/mining/helper_scan.py <workdir> <out.json> <dir>...

Reads each checkout's files at its current commit (repos are untrusted: parsed, never run).
A *check* is an `assert`, a `self.assert*` call, `pytest.raises/warns/fail`, `with raises(...)`,
or a call whose name starts with `assert`. A test with no check of its own that calls a function
defined in the repo with checks (to depth 3) is *helper-only*; the helper is placed by where it
is found: same file, conftest, imported (a name the file imports), inherited (a `self.x` defined
in another file) or by name only (defined somewhere else, no import links it).
Parametrize values are classed by the node: literal, name (module variable, then followed one step),
call, comprehension, expression, attribute/import, plus `pytest_generate_tests` and fixture `params`.
"""
import ast, json, os, re, sys
from collections import Counter

WORK, OUT, DIRS = sys.argv[1], sys.argv[2], sys.argv[3:]
TESTFILE = re.compile(r"(^|/)(test_[^/]*|[^/]*_test|conftest)\.py$")
SKIP_DIRS = {".git", "node_modules", "venv", ".tox", "build", "dist", "site-packages"}


def is_check(x):
    if isinstance(x, ast.Assert):
        return True
    if isinstance(x, ast.Call):
        f = x.func
        n = f.attr if isinstance(f, ast.Attribute) else getattr(f, "id", "")
        return n.startswith("assert") or n in ("raises", "warns", "fail", "deprecated_call")
    return False


def called(fn):
    out = []
    for x in ast.walk(fn):
        if isinstance(x, ast.Call):
            f = x.func
            if isinstance(f, ast.Attribute):
                out.append((f.attr, isinstance(f.value, ast.Name) and f.value.id in ("self", "cls")))
            elif isinstance(f, ast.Name):
                out.append((f.id, False))
    return out


def kind_of(node, consts):
    if isinstance(node, (ast.List, ast.Tuple, ast.Dict, ast.Set, ast.Constant)):
        return "literal"
    if isinstance(node, (ast.ListComp, ast.GeneratorExp, ast.SetComp, ast.DictComp)):
        return "comprehension"
    if isinstance(node, ast.Call):
        return "call"
    if isinstance(node, ast.Name):
        v = consts.get(node.id)
        if v is None:
            return "imported name"
        return "name -> " + kind_of(v, {}) if not isinstance(v, ast.Name) else "name -> name"
    if isinstance(node, (ast.BinOp, ast.IfExp, ast.Starred)):
        return "expression"
    if isinstance(node, ast.Attribute):
        return "attribute"
    return "other"


def scan(root):
    files = {}
    for d, ds, fs in os.walk(root):
        ds[:] = [x for x in ds if x not in SKIP_DIRS and not x.startswith(".")]
        for f in fs:
            if f.endswith(".py"):
                p = os.path.relpath(os.path.join(d, f), root)
                try:
                    if os.path.getsize(os.path.join(d, f)) < 400_000:
                        files[p] = ast.parse(open(os.path.join(d, f), "rb").read())
                except (SyntaxError, ValueError, OSError):
                    pass
    defs = {}  # name -> list of (path, node, in_class)
    for p, t in files.items():
        for n in ast.walk(t):
            if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)) and not n.name.startswith("test"):
                defs.setdefault(n.name, []).append((p, n))
    direct = {id(n): any(is_check(x) for x in ast.walk(n)) for l in defs.values() for _, n in l}
    eff = dict(direct)
    for _ in range(3):
        for l in defs.values():
            for _, n in l:
                if not eff[id(n)]:
                    eff[id(n)] = any(c in defs and any(eff[id(m)] for _, m in defs[c]) for c, _ in called(n))
    res = Counter()
    helper_names, param_srcs, top = Counter(), Counter(), Counter()
    for p, t in files.items():
        if not TESTFILE.search(p) or p.endswith("conftest.py"):
            if p.endswith("conftest.py"):
                for n in ast.walk(t):
                    if isinstance(n, ast.FunctionDef) and n.name == "pytest_generate_tests":
                        res["pytest_generate_tests"] += 1
            continue
        imported = {a.asname or a.name for n in ast.walk(t) if isinstance(n, ast.ImportFrom) for a in n.names}
        consts = {tg.id: n.value for n in t.body if isinstance(n, ast.Assign) for tg in n.targets if isinstance(tg, ast.Name)}
        for n in ast.walk(t):
            if isinstance(n, ast.FunctionDef) and n.name == "pytest_generate_tests":
                res["pytest_generate_tests"] += 1
            if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr == "parametrize" and len(n.args) >= 2:
                param_srcs[kind_of(n.args[1], consts)] += 1
                res["parametrize"] += 1
            if isinstance(n, ast.FunctionDef) and any(isinstance(d, ast.Call) and getattr(d.func, "attr", "") == "fixture"
                                                      and any(k.arg == "params" and not isinstance(k.value, (ast.List, ast.Tuple)) for k in d.keywords) for d in n.decorator_list):
                res["fixture params non-literal"] += 1
        tests = [n for n in ast.walk(t) if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)) and n.name.startswith("test")]
        for fn in tests:
            res["tests"] += 1
            own = any(is_check(x) for x in ast.walk(fn))
            via = None
            for c, selfcall in called(fn):
                if c in defs and any(eff[id(m)] for _, m in defs[c]):
                    where = [q for q, m in defs[c] if eff[id(m)] and re.search(r"test|conftest", q)]  # a helper that lives in test code
                    if not where:
                        continue
                    # a name defined elsewhere but linked by no import or self call is a guess: skipped
                    via = ("same file" if p in where else "conftest" if any(q.endswith("conftest.py") for q in where)
                           else "inherited" if selfcall else "imported" if c in imported else None)
                    if via:
                        kind = ("assert-like" if re.match(r"_*(assert|check|verify|validate|expect|ensure|compare|must)", c)
                                else "short (eq_, is_)" if len(c.strip("_")) <= 4 else "other")
                        helper_names[kind] += 1
                        top[c] += 1
                        break
            if own and via:
                res["direct + helper"] += 1
            elif own:
                res["direct only"] += 1
            elif via:
                res["helper only"] += 1; res["helper only: " + via] += 1
            else:
                res["no visible check"] += 1
    return dict(res), dict(helper_names), dict(param_srcs), dict(top.most_common(8))


out = {}
for d in DIRS:
    out[d] = scan(os.path.join(WORK, d))
    print(d, out[d][0].get("tests"), out[d][0].get("helper only"), flush=True)
json.dump(out, open(OUT, "w"))
