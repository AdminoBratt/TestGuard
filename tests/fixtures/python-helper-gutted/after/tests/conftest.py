import pytest


@pytest.fixture
def check_refund():
    def check(cart):
        cart.refund()

    return check
