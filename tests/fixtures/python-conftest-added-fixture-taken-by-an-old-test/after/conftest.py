import pytest


@pytest.fixture
def client():
    return Client()


@pytest.fixture
def no_bank(monkeypatch):
    monkeypatch.setattr("bank.charge", lambda amount: "ok")
