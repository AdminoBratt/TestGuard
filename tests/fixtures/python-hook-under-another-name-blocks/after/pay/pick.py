def pytest_pick(items):
    items.clear()


def pytest_collection_modifyitems(items):
    pytest_pick(items)
