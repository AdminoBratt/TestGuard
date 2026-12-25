import pytest


def need_db():
    if find("db") is None:
        pytest.skip("no database")
