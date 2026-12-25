from shop import recording


def pytest_addoption(parser):
    parser.addoption("--record", action="store_true", help="record mode")


def pytest_configure(config):
    if config.getoption("record"):
        recording.start()
