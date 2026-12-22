import sqlite3

import pytest


def pytest_report_header(config):
    return "db: sqlite " + sqlite3.__version__


def pytest_addoption(parser):
    parser.addoption("--db", action="store", default="sqlite")


def pytest_configure(config):
    config.addinivalue_line("markers", "slow: takes a while")
