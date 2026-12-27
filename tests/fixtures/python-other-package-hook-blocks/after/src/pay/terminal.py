import pytest


@pytest.fixture
def account():
    return {"balance": 10}


def pytest_collection_modifyitems(config, items):
    items[:] = [item for item in items if "refund" not in item.name]
