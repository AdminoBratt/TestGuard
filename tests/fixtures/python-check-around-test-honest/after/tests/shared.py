import pytest

import pay


@pytest.fixture(autouse=True)
def quiet():
    yield
    assert pay.LOG == []
