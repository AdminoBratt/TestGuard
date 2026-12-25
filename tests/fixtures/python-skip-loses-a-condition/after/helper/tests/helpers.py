import os

import pytest


def require_symlinks(reason: str) -> None:
    if not os.environ.get("SYMLINKS_ENABLED"):
        pytest.skip(reason)
