import pytest


@pytest.fixture
def check_refund():
    def check(cart):
        assert cart.refund() == 0

    return check
