import pytest

import pay


@pytest.fixture
def files():
    yield
    assert pay.FILES == 1
