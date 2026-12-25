from shop import recording


def pytest_addoption(parser):
    parser.addoption("--record", action="store_true", help="record mode")
    parser.addoption("--strict-prices", action="store_true", help="check every price")


def pytest_configure(config):
    if config.getoption("record"):
        recording.start()
    # Every price, not only the first.
    if config.getoption("strict_prices"):
        recording.check_prices()
