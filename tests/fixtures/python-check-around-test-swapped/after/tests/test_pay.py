import pytest

import pay


@pytest.fixture
def account():
    account = pay.Account()
    return account


@pytest.fixture
def tidy():
    yield
    assert pay.OPEN is not None


@pytest.fixture
def quiet():
    yield
    assert pay.LOG == []


def test_account(account):
    assert account.total() == 4


def test_open(tidy):
    assert pay.open_files() == 1


def test_quiet():
    assert pay.LOG is not None
    assert pay.total() == 5


@pytest.fixture
def still():
    yield


def test_still(still):
    assert pay.total() == 5
    assert pay.THREADS == 0
