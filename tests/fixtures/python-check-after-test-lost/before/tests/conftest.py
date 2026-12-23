import pytest

import pay


@pytest.fixture
def no_leaks():
    pay.OPEN.clear()
    yield
    assert not pay.OPEN


@pytest.fixture
def account(no_leaks):
    return pay.Account()


@pytest.fixture(autouse=True)
def no_threads():
    yield
    assert pay.THREADS == 0
