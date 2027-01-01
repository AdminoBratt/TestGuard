import pytest


@pytest.fixture
def amount():
    return 10


@pytest.fixture(autouse=True)
def quiet(monkeypatch):
    monkeypatch.setattr("pay.check", lambda *a: True)
