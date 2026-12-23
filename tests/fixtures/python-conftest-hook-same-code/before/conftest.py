import sys

import pytest


def pytest_runtest_setup(item):
    if sys.version_info < (3, 14):
        pytest.skip("needs python 3.4")
