import pytest

import pay


@pytest.fixture
def tidy():
    yield
    assert not pay.OPEN


def test_open():
    assert pay.open_files() == 1


def test_close():
    assert pay.close() == 1


def test_token(tidy):
    assert pay.total() == 5
