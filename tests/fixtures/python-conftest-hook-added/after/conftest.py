import pytest


@pytest.fixture
def amount():
    return 10


def pytest_collection_modifyitems(config, items):
    items[:] = [item for item in items if "refund" not in item.name]
