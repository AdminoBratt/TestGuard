import pytest


def needs_db():
    pytest.skip("no db")
