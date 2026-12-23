import sys

import pytest


def pytest_runtest_setup(item: pytest.Item) -> None:
    """Free threading came late."""
    # See the docs.
    if sys.version_info < (3, 14):
        pytest.skip("needs python 3.14")
