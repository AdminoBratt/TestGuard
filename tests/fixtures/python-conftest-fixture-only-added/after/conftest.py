import json

import pytest


class FakeBank:
    rate = 2

    def convert(self, amount):
        return amount * self.rate


@pytest.fixture
def amount():
    return 10


@pytest.fixture(scope="session")
def bank():
    """A bank for the new tests."""
    return json.loads("{}") or FakeBank()
