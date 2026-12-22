import pytest


def pytest_report_header(config):
    return "database: sqlite"


def pytest_addoption(parser):
    parser.addoption("--db", action="store", default="sqlite")
    parser.addoption("--url", default=None)


def pytest_configure(config):
    config.addinivalue_line("markers", "slow: takes a while")
    config.addinivalue_line("markers", "db: needs a database")
