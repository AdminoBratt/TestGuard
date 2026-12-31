def pytest_pick(items):
    items.sort()


def pytest_collection_modifyitems(items):
    pytest_pick(items)
