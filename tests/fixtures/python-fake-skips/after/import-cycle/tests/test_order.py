from pay import pay
from tests.orders import order


def test_order():
    gateway, amount = order()
    assert pay(gateway, amount) == "paid"
