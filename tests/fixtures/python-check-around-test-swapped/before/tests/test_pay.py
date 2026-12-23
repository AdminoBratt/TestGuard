import pytest

import pay


@pytest.fixture
def account():
    account = pay.Account()
    assert account.items
    return account


@pytest.fixture
def tidy():
    yield
    assert not pay.OPEN


@pytest.fixture
def quiet():
    yield
    assert pay.LOG == []


def test_account(account):
    assert account.total() == 4


def test_open(tidy):
    assert pay.open_files() == 1


def test_quiet(quiet):
    assert pay.total() == 5


@pytest.fixture
def still():
    yield
    assert pay.THREADS == 0


def test_still(still):
    assert pay.total() == 5
