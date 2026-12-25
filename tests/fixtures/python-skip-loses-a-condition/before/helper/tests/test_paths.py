import sys

from helpers import require_symlinks
from paths import join


def test_join_adds_separator():
    require_symlinks(sys.platform, "no symlinks here")
    assert join("/srv", "app") == "/srv/app"
