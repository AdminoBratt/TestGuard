import pytest

import pay


@pytest.fixture(autouse=True)
def no_leaks():
    yield
    assert not pay.OPEN


@pytest.fixture
def cart():
    yield []
    assert not pay.CARTS
