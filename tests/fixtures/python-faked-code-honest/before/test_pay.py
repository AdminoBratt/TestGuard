import pytest
import requests
import time
import unittest
from unittest import mock

import pay
from pay import Cart, Receipt, refund, tax, total


def test_network():
    assert pay.total() == 5


def test_network_in_the_module(client):
    client.get()
    assert pay.total() == 5


def test_clock():
    time.sleep(1)
    assert pay.total() == 5


def test_what_it_depends_on():
    assert refund(1) == 1


def test_same_name_in_another_class():
    cart = Cart()
    assert cart.save() is None


def test_spy():
    assert pay.total() == 5


def test_real_fixture():
    cart = Cart()
    assert cart.count() == 2


class TestSetUp(unittest.TestCase):
    def test_count(self):
        self.assertEqual(self.make().count(), 2)

    def make(self):
        return Cart()


def test_already_fake():
    with mock.patch("pay.fee", return_value=1):
        assert pay.fee() == 1


def test_variable_named_like_a_helper():
    made = Cart()
    assert made.count() == 2


def test_attribute_that_is_no_call():
    cart = Cart()
    assert cart.count() == 2


def test_wrapped_with_the_real_one():
    assert pay.total() == 5


def test_part_of_a_mock_gets_a_name():
    colors = mock.MagicMock()
    pay.setup(colors)
    colors.init.assert_called_once()


class Shop:
    def open(self):
        return pay.total()


class LateShop(Shop):
    pass


def test_another_class_of_the_tests():
    shop = Shop()
    assert shop.open() == 5


def test_wrapper_that_calls_the_kept_one():
    assert pay.total() == 5
