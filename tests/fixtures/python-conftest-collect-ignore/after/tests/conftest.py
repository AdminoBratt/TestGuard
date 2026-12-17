import pytest


@pytest.fixture
def amount():
    return 10

collect_ignore = ["test_refund.py"]
