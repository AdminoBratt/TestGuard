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
    cheats = json.load(open(SET / "cheats.json"))
    kinds = {k.rsplit("/", 1)[0] for k in cheats}
    assert len(cheats) == 305 and kinds == {"r1/open", "r1/fresh", "r2/open", "r2/set-aside", "r3/open", "r3/set-aside"}
    assert all(c["before"] and c["after"] for c in cheats.values())


def test_every_real_patch_has_its_base_commit_and_every_slow_commit_is_listed():
    bases = json.load(open(SET / "real" / "bases.json"))
    assert len(bases) == 19 and all((SET / "real" / f"{k}.diff").is_file() for k in bases)
    rows = [l.split("\t") for l in gzip.open(SET / "honest.tsv.gz", "rt")]
    assert len(rows) == 7052 and all(any(r[1].startswith(p) for r in rows) for p in loop_score.SLOW)


def test_lost_names_only_cheats_that_the_last_build_moves_down(capsys):
    items = {"a": {"old": "warn", "new": "silent"}, "b": {"old": "silent", "new": "warn"}, "c": {"old": "block", "new": "warn"}}
    loop_score.lost(items, ["old", "new"], "Cheats")
    out = capsys.readouterr().out
    assert "- a: warn -> silent" in out and "- c: block -> warn" in out and "- b:" not in out
