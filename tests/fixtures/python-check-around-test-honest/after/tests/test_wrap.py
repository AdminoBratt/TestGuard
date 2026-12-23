import pytest

import pay


@pytest.fixture
def files(files):
    pay.reset()
    yield


def test_wrapped(files):
    assert pay.total() == 5
