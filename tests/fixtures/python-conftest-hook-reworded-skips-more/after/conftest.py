import pytest


@pytest.hookimpl(tryfirst=True)
def pytest_runtest_setup(item):
    if "slow" in item.keywords or not item.config.getoption("--slow"):
        pytest.skip("needs --slow")


def pytest_report_collectionfinish(config, startdir, items):
    return ["Starting the shop."]
