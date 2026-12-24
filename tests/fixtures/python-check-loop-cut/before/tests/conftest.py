import pytest


@pytest.fixture
def shared():
    return [((), 0), ((2, 2), 5)]
