import pytest
import requests
import time
import unittest
from unittest import mock

import pay
from tests import simple as shipping
from pay import Cart, Receipt, refund, total


def test_setattr(monkeypatch):
    monkeypatch.setattr(pay, "total", lambda: 5)
    assert pay.total() == 5


@mock.patch("pay.fee", return_value=1)
def test_patched_by_path(fee):
    assert pay.fee() == 1


def test_patched_class():
    cart = Cart()
    with mock.patch.object(Cart, "count", return_value=2):
        assert cart.count() == 2


def test_method_replaced():
    cart = Cart()
    cart.weight = lambda: 3
    assert cart.weight() == 3


def test_object_is_a_mock():
    basket = mock.Mock()
    basket.size.return_value = 2
    assert basket.size() == 2


def test_local_function():
    def refund(x):
        return x

    assert refund(1) == 1


class FourLines(Receipt):
    def lines(self):
        return 4


def test_stand_in_class():
    assert FourLines().lines() == 4


def tax(amount):
    return 1


def test_function_of_the_tests():
    assert tax(4) == 1


@pytest.fixture
def order():
    order = mock.Mock()
    order.price.return_value = 5
    return order


def test_fixture_gives_a_mock(order):
    assert order.price() == 5


def test_same_fixture(order):
    assert order.price() > 0


class TestAutouse:
    @pytest.fixture(autouse=True)
    def quiet(self, monkeypatch):
        monkeypatch.setattr("pay.rate", lambda: 2)

    def test_rate(self):
        assert pay.rate() == 2


class TestSetUp(unittest.TestCase):
    def setUp(self):
        patcher = mock.patch("pay.bill", return_value=9)
        patcher.start()
        self.addCleanup(patcher.stop)

    def test_bill(self):
        self.assertEqual(pay.bill(), 9)


@mock.patch("test_pay.total", lambda: 5)
def test_module_imported_here():
    assert total() == 5


def test_keyword_arguments(monkeypatch):
    monkeypatch.setattr(pay, name="vat", value=lambda: 1)
    with mock.patch(target="pay.net", return_value=4):
        assert pay.vat() == 1
        assert pay.net() == 4
    with mock.patch.object(pay, attribute="gross", return_value=5):
        assert pay.gross() == 5


@pytest.fixture
def parcel(monkeypatch):
    made = pay.Parcel()
    monkeypatch.setattr(made, "postage", lambda: 3)
    return made


def test_fixture_changes_its_object(parcel):
    assert parcel.postage() == 3


def test_module_of_the_tests():
    assert shipping.cost() == 7
