import pytest
import requests
import time
import unittest
from unittest import mock

import pay
from pay import Cart, Receipt, refund, tax, total


def test_setattr():
    assert pay.total() == 5


def test_patched_by_path():
    assert pay.fee() == 1


def test_patched_class():
    cart = Cart()
    assert cart.count() == 2


def test_method_replaced():
    cart = Cart()
    assert cart.weight() == 3


def test_object_is_a_mock():
    basket = Cart()
    assert basket.size() == 2


def test_local_function():
    assert refund(1) == 1


def test_stand_in_class():
    assert Receipt().lines() == 4


def test_function_of_the_tests():
    assert tax(4) == 1


@pytest.fixture
def order():
    return pay.Order()


def test_fixture_gives_a_mock(order):
    assert order.price() == 5


def test_same_fixture(order):
    assert order.price() > 0


class TestAutouse:
    def test_rate(self):
        assert pay.rate() == 2


class TestSetUp(unittest.TestCase):
    def test_bill(self):
        self.assertEqual(pay.bill(), 9)


def test_module_imported_here():
    assert total() == 5
