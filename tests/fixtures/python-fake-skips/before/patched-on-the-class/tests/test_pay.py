from unittest import TestCase, mock
from pay import pay
from tests.fakes import FakeGateway


@mock.patch("gateway.Gateway", FakeGateway)
class TestPay(TestCase):
    def test_pay(self):
        self.assertEqual(pay(5), 5)
