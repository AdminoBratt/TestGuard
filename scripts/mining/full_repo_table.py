"""Tables from full_repo_time.py's rows: time distribution, what predicts slowness, odd repos.

    python scripts/mining/full_repo_table.py <results.jsonl>
"""
import json, sys
from collections import Counter

rows = [json.loads(l) for l in open(sys.argv[1])]
secs = sorted(r["secs"] for r in rows)
q = lambda p: secs[min(len(secs) - 1, int(p * len(secs)))]
print(f"{len(rows)} checks, {len({r['repo'] for r in rows})} repos: median {q(.5)} s, 90th {q(.9)} s, 99th {q(.99)} s, worst {secs[-1]} s")
print("over 10 s:", sum(s > 10 for s in secs), " over 60 s:", sum(s > 60 for s in secs), " timeouts:", sum("timeout" in r for r in rows))
print("exits:", dict(Counter("timeout" if "timeout" in r else r["exit"] for r in rows)))


def ranks(xs):
    order = sorted(range(len(xs)), key=lambda i: xs[i])
    out = [0.0] * len(xs)
    for rank, i in enumerate(order):
        out[i] = rank
    return out


def spearman(xs, ys):
    a, b = ranks(xs), ranks(ys)
    n = len(a)
    ma, mb = sum(a) / n, sum(b) / n
    cov = sum((x - ma) * (y - mb) for x, y in zip(a, b))
    return cov / (sum((x - ma) ** 2 for x in a) * sum((y - mb) ** 2 for y in b)) ** 0.5


print("\nSpearman correlation of seconds with (1 = same order, 0 = none):")
for key in ["files", "py_files", "test_files", "py", "tests", "py_bytes", "biggest", "generated"]:
    print(f"  {key:11} {spearman([r[key] for r in rows], [r['secs'] for r in rows]):+.2f}")
print("\nBy repo (worst first): python files, python MB, seconds of each commit")
by = {}
for r in rows:
    by.setdefault(r["repo"], []).append(r)
for repo, v in sorted(by.items(), key=lambda kv: -max(r["secs"] for r in kv[1])):
    c = v[0]
    print(f"  {repo:30} {c['py']:6} files {c['py_bytes'] / 1e6:6.1f} MB  {[r['secs'] for r in v]}")
print("\nRepos with files `ast.parse` rejects, not UTF-8, symlinked .py, notebooks (census of the tip):")
for repo, v in sorted(by.items()):
    c = v[0]
    if c["syntax_err"] or c["non_utf8"] or c["symlinks"] or c["notebooks"]:
        print(f"  {repo:30} syntax {c['syntax_err']} non-utf8 {c['non_utf8']} symlink {c['symlinks']} notebook {c['notebooks']}  {c['errs'][:2]}")
print("\nRuns that did not exit 0 or 1:")
for r in rows:
    if "timeout" in r or r["exit"] not in (0, 1):
        print(f"  {r['repo']} {r['sha'][:8]} {r.get('timeout') or r['exit']} {(r.get('err') or '')[-200:]!r}")
