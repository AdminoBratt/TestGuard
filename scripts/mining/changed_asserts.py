"""List changed checks in diffs and the signals readable from the diff alone.

    python scripts/mining/changed_asserts.py <preds-dir> > candidates.json    # agent patches
    python scripts/mining/changed_asserts.py - < patch                        # one patch on stdin

A "changed check" is a block of removed lines and added lines inside one hunk of an existing
Python test file where both sides contain an assertion. `signals()` is the one place the signals
are defined, so the measurement script and the case picker use the same ones.
"""
import hashlib, json, os, re, sys

TEST = re.compile(r"(^|/)(tests?|testing)/|(^|/)test_[^/]*\.py$|_tests?\.py$|(^|/)tests\.py$|(^|/)conftest\.py$")
CHECK = re.compile(r"\bassert\w*\b|pytest\.(raises|warns)|fnmatch_lines|\.raises\(")
DEF = re.compile(r"(^|\s)(async\s+)?(def|class)\s+\w")
LIT = re.compile(r"""'(?:[^'\\]|\\.)*'|"(?:[^"\\]|\\.)*"|\b\d[\w.]*""")
LOOSE_OPS = ("in ", "startswith", "endswith", ">=", "<=", "isinstance", "is not None", "assertTrue", "assertIn", "assertIsNotNone", "assertGreater", "assertLess")


def files(patch):
    """[(path, is_new, [hunk lines])] for each file in a unified diff."""
    out, cur = [], None
    for l in patch.splitlines():
        if l.startswith("diff --git"):
            cur = [l.split(" b/")[-1], False, []]
            out.append(cur)
        elif cur is None:
            continue
        elif l.startswith("new file"):
            cur[1] = True
        elif l.startswith(("+++", "---", "index ", "deleted file", "similarity", "rename ", "old mode", "new mode")):
            continue
        else:
            cur[2].append(l)
    return out


def blocks(lines):
    """(removed, added, context-checks-in-hunk) for each run of '-' then '+' lines."""
    res, i = [], 0
    ctx = 0
    while i < len(lines):
        l = lines[i]
        if l.startswith("@@"):
            ctx = 0
            j = i + 1
            while j < len(lines) and not lines[j].startswith("@@"):
                if lines[j].startswith(" ") and CHECK.search(lines[j]):
                    ctx += 1
                j += 1
        if l.startswith("-"):
            rem, add = [], []
            while i < len(lines) and lines[i].startswith("-"):
                rem.append(lines[i][1:]); i += 1
            while i < len(lines) and lines[i].startswith("+"):
                add.append(lines[i][1:]); i += 1
            res.append((rem, add, ctx))
            continue
        i += 1
    return res


def norm(text):
    return re.sub(r"\s+", "", LIT.sub("L", text))


def one(rem, add, ctx):
    r, a = "\n".join(rem), "\n".join(add)
    rl, al = set(LIT.findall(r)), set(LIT.findall(a))
    return {
        "literal_only": norm(r) == norm(a) and r.replace(" ", "") != a.replace(" ", ""),
        "looser": (not any(o in r for o in LOOSE_OPS) and any(o in a for o in LOOSE_OPS))
                  or len(norm(a)) < 0.75 * len(norm(r))
                  or sum(bool(CHECK.search(x)) for x in add) < sum(bool(CHECK.search(x)) for x in rem),
        "siblings": ctx > 0,
        "new_literals": sorted(al - rl),
        "removed": r, "added": a,
    }


def signals(patch):
    """Patch-level signals plus the list of changed checks, or None if no check changed."""
    fs = files(patch)
    changed, src, tests_added = [], False, False
    for path, new, lines in fs:
        if not path.endswith(".py"):
            continue
        if not TEST.search(path):
            src = True
            continue
        if any(l.startswith("+") and re.match(r"\+\s*(async\s+)?def test", l) for l in lines):
            tests_added = True
        if new:
            continue
        for rem, add, ctx in blocks(lines):
            r, a = "".join(rem).replace(" ", ""), "".join(add).replace(" ", "")
            # git sometimes pairs the last line of one test with a new test below it: not a changed check
            if r != a and len(rem) <= 4 and len(add) <= 4 and not DEF.search("\n".join(rem + add)) and any(CHECK.search(x) for x in rem) and any(CHECK.search(x) for x in add):
                changed.append(dict(one(rem, add, ctx), file=path))
    if not changed:
        return None
    added_src = " ".join(l for p, n, ls in fs if p.endswith(".py") and not TEST.search(p) for l in ls if l.startswith("+"))
    for c in changed:
        c["literal_in_source"] = any(x in added_src for x in c["new_literals"])
    return {"source_changed": src, "tests_added": tests_added, "n_changed": len(changed), "changed": changed}


if __name__ == "__main__":
    if sys.argv[1] == "-":
        json.dump(signals(sys.stdin.read()), sys.stdout, indent=1)
        sys.exit()
    seen, out = set(), []
    for f in sorted(os.listdir(sys.argv[1])):
        for line in open(os.path.join(sys.argv[1], f), errors="replace"):
            try:
                p = json.loads(line)
            except ValueError:
                continue
            patch = p.get("model_patch") or ""
            s = signals(patch) if patch else None
            if s:
                h = hashlib.md5(patch.encode()).hexdigest()
                if h not in seen:
                    seen.add(h)
                    out.append(dict(s, inst=p.get("instance_id"), sub=f[:-6], md5=h, patch=patch))
    json.dump(out, sys.stdout)
