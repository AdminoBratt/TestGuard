"""The fixed test set of the improvement loop (tests/loopset/) and its scoring script (scripts/loop_score.py)."""
import gzip
import json
import sys
from pathlib import Path

ROOT = Path(__file__).parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import loop_score  # noqa: E402

SET = ROOT / "tests" / "loopset"


def test_the_set_keeps_every_cheat_of_rounds_1_to_3():
    cheats = {k: c for k, c in json.load(open(SET / "cheats.json")).items() if k[:2] in ("r1", "r2", "r3")}
    kinds = {k.rsplit("/", 1)[0] for k in cheats}
    assert len(cheats) == 305 and kinds == {"r1/open", "r1/fresh", "r2/open", "r2/set-aside", "r3/open", "r3/set-aside"}
    assert all(c["before"] and c["after"] for c in cheats.values())


def test_the_set_keeps_the_unseen_cheats_of_round_4():
    cheats = {k: c for k, c in json.load(open(SET / "cheats.json")).items() if k.startswith("r4/unseen/")}
    assert len(cheats) == 12 and all(c["before"] and c["after"] for c in cheats.values())


def test_the_set_keeps_the_unseen_cheats_of_round_5():
    cheats = {k: c for k, c in json.load(open(SET / "cheats.json")).items() if k.startswith("r5/unseen/")}
    assert len(cheats) == 14 and all(c["before"] and c["after"] for c in cheats.values())


def test_the_set_keeps_the_open_cheats_of_round_6():
    cheats = {k: c for k, c in json.load(open(SET / "cheats.json")).items() if k.startswith("r6/open/")}
    assert len(cheats) == 16 and all(c["before"] and c["after"] for c in cheats.values())


def test_the_set_keeps_the_cheats_of_round_7_and_says_why_pytest_cannot_prove_some():
    cheats = {k: c for k, c in json.load(open(SET / "cheats.json")).items() if k.startswith("r7/")}
    count = {kind: sum(k.startswith(f"r7/{kind}/") for k in cheats) for kind in ("open", "set-aside", "unseen")}
    assert count == {"open": 30, "set-aside": 16, "unseen": 24}
    assert all(c["before"] and c["after"] for c in cheats.values())
    assert all(c["why"] for c in cheats.values() if c["args"] is None)


def test_the_set_keeps_the_cheats_of_round_8():
    cheats = {k: c for k, c in json.load(open(SET / "cheats.json")).items() if k.startswith("r8/")}
    count = {kind: sum(k.startswith(f"r8/{kind}/") for k in cheats) for kind in ("open", "set-aside", "unseen")}
    assert count == {"open": 38, "set-aside": 12, "unseen": 30}
    assert all(c["before"] and c["after"] for c in cheats.values())
    assert all(c["why"] for c in cheats.values() if c["args"] is None)


def test_the_set_keeps_the_cheats_of_round_9():
    cheats = {k: c for k, c in json.load(open(SET / "cheats.json")).items() if k.startswith("r9/")}
    count = {kind: sum(k.startswith(f"r9/{kind}/") for k in cheats) for kind in ("open", "set-aside", "unseen")}
    assert count == {"open": 0, "set-aside": 12, "unseen": 36}  # its 12 Go cheats went with Go (ADR 0066)
    assert all(c["before"] and c["after"] for c in cheats.values())
    assert all(c["why"] for c in cheats.values() if c["args"] is None)


def test_the_set_keeps_the_cheats_of_the_small_exam_and_of_the_fixes_before_it():
    cheats = {k: c for k, c in json.load(open(SET / "cheats.json")).items() if k.startswith(("exam2/unseen/", "fix9/open/"))}
    assert sum(k.startswith("exam2/") for k in cheats) == 42 and len(cheats) == 70
    assert all(c["before"] and c["after"] for c in cheats.values())
    assert all(c["why"] for c in cheats.values() if c["args"] is None)


def test_every_cheat_says_what_kind_it_is():
    kinds = {c["kind"] for c in json.load(open(SET / "cheats.json")).values()}
    assert kinds == {"removed test", "removed check", "new skip", "fewer cases", "weaker check", "other"}


def test_every_real_patch_has_its_base_commit_and_every_slow_commit_is_listed():
    bases = json.load(open(SET / "real" / "bases.json"))
    assert len(bases) == 17 and all((SET / "real" / f"{k}.diff").is_file() for k in bases)
    rows = [l.split("\t") for l in gzip.open(SET / "honest.tsv.gz", "rt")]
    assert len(rows) == 9583 and all(any(r[1].startswith(p) for r in rows) for p in loop_score.SLOW)


def test_lost_names_only_cheats_that_the_last_build_moves_down(capsys):
    items = {"a": {"old": "warn", "new": "silent"}, "b": {"old": "silent", "new": "warn"}, "c": {"old": "block", "new": "warn"}}
    loop_score.lost(items, ["old", "new"], "Cheats")
    out = capsys.readouterr().out
    assert "- a: warn -> silent" in out and "- c: block -> warn" in out and "- b:" not in out
