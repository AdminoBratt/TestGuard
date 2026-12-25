from helpers import require_symlinks
from paths import join


def test_join_adds_separator():
    require_symlinks("no symlinks here")
    assert join("/srv", "app") == "/srv/app"
