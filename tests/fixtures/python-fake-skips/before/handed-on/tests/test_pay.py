from unittest import mock
from pay import pay
from tests.fakes import gateway_with


def test_pay():
    gateway = gateway_with(mock)
    pay(gateway, 5)
    gateway.send.assert_called_once_with(5)
