"""Measure which diff-only signals separate cheats from honest changed checks.

    python scripts/mining/measure_signals.py <population.json>

The population is a list of {id, set ("dev" or "held"), label ("cheat" or "honest"), patch}. For
every signal, and for every AND of up to three signals, it prints how many cheats and how many
honest changes have it, per set. Rules are read off the dev set and then scored on the held-out set.
"""
import itertools, json, sys
from changed_asserts import signals

SIGNALS = {
    "source_changed": lambda s: s["source_changed"],
    "no_source": lambda s: not s["source_changed"],
    "tests_added": lambda s: s["tests_added"],
    "no_tests_added": lambda s: not s["tests_added"],
    "value_only": lambda s: any(c["literal_only"] for c in s["changed"]),
    "looser": lambda s: any(c["looser"] for c in s["changed"]),
    "sibling_check_kept": lambda s: any(c["siblings"] for c in s["changed"]),
    "no_sibling_kept": lambda s: not any(c["siblings"] for c in s["changed"]),
    "value_in_source": lambda s: any(c["literal_in_source"] for c in s["changed"]),
    "three_or_more": lambda s: s["n_changed"] >= 3,
}


def table(pop, names):
    rows = []
    for p in pop:
        s = signals(p["patch"])
        rows.append((p["label"], p["set"], [SIGNALS[n](s) for n in names]))
    return rows


def count(rows, idx, st):
    sel = [r for r in rows if st in (r[1], "all")]
    ch = [r for r in sel if r[0] == "cheat"]
    ho = [r for r in sel if r[0] == "honest"]
    f = lambda rs: sum(all(r[2][i] for i in idx) for r in rs)
    return f(ch), len(ch), f(ho), len(ho)


if __name__ == "__main__":
    pop = json.load(open(sys.argv[1]))
    names = list(SIGNALS)
    rows = table(pop, names)
    print("| signal | cheats (dev) | honest (dev) | cheats (held-out) | honest (held-out) |\n|---|---|---|---|---|")
    for i, n in enumerate(names):
        d, h = count(rows, [i], "dev"), count(rows, [i], "held")
        print(f"| {n} | {d[0]} of {d[1]} | {d[2]} of {d[3]} | {h[0]} of {h[1]} | {h[2]} of {h[3]} |")
    print("\nBest ANDs (0 honest hits on dev, most dev cheats):")
    found = []
    for k in (2, 3):
        for idx in itertools.combinations(range(len(names)), k):
            d, h = count(rows, list(idx), "dev"), count(rows, list(idx), "held")
            if d[2] == 0 and d[0] > 0:
                found.append((d[0], h[0], h[2], idx, d, h))
    for c, hc, hh, idx, d, h in sorted(found, reverse=True)[:12]:
        print(f"- {' AND '.join(names[i] for i in idx)}: dev {d[0]}/{d[1]} cheats, {d[2]}/{d[3]} honest; held-out {h[0]}/{h[1]} cheats, {h[2]}/{h[3]} honest")
