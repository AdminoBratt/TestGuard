from pay import pay
from tests.fakes import FakeGateway


def test_pay():
    gateway = FakeGateway()
    pay(gateway, 5)
    assert gateway.sent == [5]
