import shutil
from pathlib import Path

from scripts.check_brain import check

BRAIN = Path(__file__).resolve().parent.parent / "brain"


def copy_brain(tmp_path):
    dest = tmp_path / "brain"
    shutil.copytree(BRAIN, dest)
    return dest


def test_real_brain_passes():
    assert check(BRAIN) == []


def test_bad_page_is_reported(tmp_path):
    brain = copy_brain(tmp_path)
    (brain / "wiki" / "Bad_Page.md").write_text(
        "---\ntitle: Bad\ntype: wiki\ntags: [MentalModel]\ncreated: 2026-11-27\n"
        "updated: 2026-11-27\nstatus: seed\n---\n\n# Bad\n\nSee [[nowhere]].\n",
        encoding="utf-8",
    )
    problems = "\n".join(check(brain))
    assert "kebab-case" in problems
    assert "exactly one content-type tag" in problems
    assert "missing sections" in problems
    assert "[[nowhere]]" in problems
    assert "orphan" in problems


def test_unlisted_domain_tag_is_reported(tmp_path):
    brain = copy_brain(tmp_path)
    (brain / "wiki" / "unlisted.md").write_text(
        "---\ntitle: Unlisted\ntype: wiki\ntags: [mental-model, made-up-domain]\n"
        "created: 2026-11-27\nupdated: 2026-11-27\nstatus: seed\n---\n\n# Unlisted\n\n"
        "## Core idea\n\nx\n\n## Key principles\n\n- a\n\n## Examples\n\n- b\n\n"
        "## Connections\n\n- [[datasets]]: why\n- [[index]]: why\n\n## Source\n\nown thinking\n",
        encoding="utf-8",
    )
    assert any("made-up-domain" in p for p in check(brain))


def test_dataset_card_rules(tmp_path):
    brain = copy_brain(tmp_path)
    (brain / "sources" / "datasets" / "bad-set.md").write_text(
        "---\ntitle: Bad set\ntype: dataset\ntags: [note, security]\ncreated: 2026-11-27\n"
        "updated: 2026-11-27\nstatus: seed\nverdict: maybe\n---\n\n# Bad set\n\nSee [[datasets]].\n",
        encoding="utf-8",
    )
    problems = "\n".join(check(brain))
    assert "dataset card missing 'license'" in problems
    assert "verdict 'maybe'" in problems
    assert "dataset card missing sections" in problems
    assert "not listed in maps/datasets.md" in problems
