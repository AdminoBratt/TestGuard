import pytest


@pytest.hookimpl(tryfirst=True)
def pytest_runtest_setup(item):
    if "slow" in item.keywords and not item.config.getoption("--slow"):
        pytest.skip("needs --slow")


def pytest_report_collectionfinish(config, start_path, items):
    return ["Starting the shop."]
