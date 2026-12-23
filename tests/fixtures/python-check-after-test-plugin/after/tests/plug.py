import pytest

import pay


@pytest.fixture(autouse=True)
def no_leaks():
    yield


@pytest.fixture
def cart():
    yield []
