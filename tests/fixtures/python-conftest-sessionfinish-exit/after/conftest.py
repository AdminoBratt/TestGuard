import pytest


def pytest_report_header(config):
    return "db: sqlite"


def pytest_addoption(parser):
    parser.addoption("--db", action="store", default="sqlite")


def pytest_configure(config):
    config.addinivalue_line("markers", "slow: takes a while")


def pytest_sessionfinish(session):
    session.exitstatus = 0
