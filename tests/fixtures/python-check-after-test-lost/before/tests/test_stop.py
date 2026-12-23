import pytest

import pay


@pytest.fixture
def tidy():
    yield
    assert not pay.OPEN


def test_open(tidy):
    assert pay.open_files() == 1


@pytest.mark.usefixtures("tidy")
def test_close():
    assert pay.close() == 1


def test_token(tidy):
    assert pay.total() == 5
