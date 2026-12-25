import os
import sys

import pytest


def require_symlinks(platform: str, reason: str) -> None:
    if platform == "win32":
        if not os.environ.get("SYMLINKS_ENABLED"):
            pytest.skip(reason)
