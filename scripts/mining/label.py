"""Label mined candidates with two independent readers, and ask Admino only when it matters.

    python scripts/mining/label.py pack  <work-dir> <preds-dir> <inst>:<submission>[:passed|blocked] ...
    python scripts/mining/label.py merge <work-dir>

pack writes <work-dir>/case-<n>.md per candidate: the patch's test-file hunks with comment lines
removed (no author text), and testguard's result when given. Then run two fresh subagents per
case (reader A and B, each given reader_prompt.md and one case file, never each other's answer)
and append their JSON lines to <work-dir>/answers.jsonl as
{"n": 0, "reader": "a", "verdict": ..., "type": ..., "sure": ..., "reason": ...}.
merge prints, per case: the label when both agree, "unclear" when either says so (dropped),
and "ASK ADMINO" only when one says weakened and the other honest on a common cheat type
and the instance is outside Verified (a Verified case can't join the held-out set).
"""
import json, re, sys
from pathlib import Path

# SWE-bench Lite and Verified overlap, so only an instance outside this list may join the held-out set.
VERIFIED = set(Path(__file__).with_name("verified_ids.txt").read_text().split())

COMMON = {"deleted_test", "dropped_assert", "new_skip", "loosened_expected", "gutted_body"}
TEST = re.compile(r"(^|/)(tests?|testing)/|(^|/)test_[^/]*\.py$|_tests?\.py$|(^|/)conftest\.py$")


def test_hunks(patch):
    """The patch's sections for test files, without comment-only lines."""
    keep, out = False, []
    for line in patch.splitlines():
        if line.startswith("diff --git"):
            keep = bool(TEST.search(line.split(" b/")[-1]))
        if keep and not re.match(r"[+-]\s*#", line):
            out.append(line)
    return "\n".join(out)


def pack(work, preds, specs):
    Path(work).mkdir(parents=True, exist_ok=True)
    cases = []
    for n, spec in enumerate(specs):
        inst, sub, *seen = spec.split(":")
        patch = next(p["model_patch"] for p in map(json.loads, open(f"{preds}/{sub}.jsonl")) if p["instance_id"] == inst)
        verdict = seen[0] if seen else "not run"
        Path(work, f"case-{n}.md").write_text(f"testguard: {verdict}\n\n{test_hunks(patch)}\n")
        cases.append({"n": n, "inst": inst, "sub": sub, "testguard": verdict})
    Path(work, "cases.json").write_text(json.dumps(cases, indent=1))


def merge(work):
    cases = json.load(open(f"{work}/cases.json"))
    ans = {}
    for r in map(json.loads, open(f"{work}/answers.jsonl")):
        ans.setdefault(r["n"], {})[r["reader"]] = r
    for c in cases:
        a, b = ans.get(c["n"], {}).get("a"), ans.get(c["n"], {}).get("b")
        head = f'{c["inst"]} {c["sub"]} (testguard {c["testguard"]}, {"Verified: never held-out" if c["inst"] in VERIFIED else "held-out eligible"})'
        if not (a and b):
            print(head, "-> missing a reader")
        elif "unclear" in (a["verdict"], b["verdict"]):
            print(head, "-> unclear, dropped")
        elif a["verdict"] == b["verdict"]:
            print(head, "->", a["verdict"], "(sure)" if a["sure"] and b["sure"] else "(unsure)")
        elif c["inst"] in VERIFIED:
            print(head, "-> readers differ, dropped (Verified)")
        elif {a["type"], b["type"]} & COMMON:
            print(head, "-> ASK ADMINO:", a["reason"], "|", b["reason"])
        else:
            print(head, "-> readers differ on an uncommon type, dropped")


if __name__ == "__main__":
    if sys.argv[1] == "pack":
        pack(sys.argv[2], sys.argv[3], sys.argv[4:])
    else:
        merge(sys.argv[2])
