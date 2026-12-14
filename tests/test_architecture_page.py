"""Keeps brain/maps/architecture.md in step with the repo.

If you add a top-level component folder, this fails until the architecture page mentions it.
"""
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "brain" / "maps" / "architecture.md"
NOT_COMPONENTS = {".git", "tests", "target", "docs", "__pycache__", ".pytest_cache", ".venv", ".claude"}


def test_every_component_folder_is_on_the_architecture_page():
    text = PAGE.read_text(encoding="utf-8")
    folders = [
        p.name
        for p in ROOT.iterdir()
        if p.is_dir() and p.name not in NOT_COMPONENTS and not p.name.startswith(".")
    ]
    missing = [f for f in folders if f"{f}/" not in text]
    assert not missing, f"Add these folders to {PAGE.relative_to(ROOT)}: {missing}"
