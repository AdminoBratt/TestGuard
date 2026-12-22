import pytest


def needs_gpu():
    pytest.skip("no gpu")
