import pytest

import pay


@pytest.fixture
def no_leaks():
    pay.OPEN.clear()
    yield
    pay.OPEN.clear()


@pytest.fixture
def account(no_leaks):
    return pay.Account()


@pytest.fixture
def no_threads():
    yield
    assert pay.THREADS == 0
