import pytest
import requests
import time
import unittest
from unittest import mock

import pay
from pay import Cart, Receipt, refund, tax, total


def test_network(monkeypatch):
    monkeypatch.setattr(requests, "get", mock.Mock())
    assert pay.total() == 5


@mock.patch("pay.requests.get")
def test_network_in_the_module(get, client):
    client.get()
    assert pay.total() == 5


def test_clock(monkeypatch):
    monkeypatch.setattr(time, "sleep", lambda s: None)
    time.sleep(1)
    assert pay.total() == 5


def test_what_it_depends_on(monkeypatch):
    monkeypatch.setattr(pay, "RATE", 2)
    monkeypatch.setattr(pay, "log", lambda text: None)
    assert refund(1) == 1


@mock.patch("pay.Session.save")
def test_same_name_in_another_class(save):
    cart = Cart()
    assert cart.save() is None


def test_spy():
    with mock.patch.object(pay, "total", wraps=pay.total):
        assert pay.total() == 5


@pytest.fixture
def cart():
    return Cart()


def test_real_fixture(cart):
    assert cart.count() == 2


class TestSetUp(unittest.TestCase):
    def setUp(self):
        self.cart = Cart()

    def test_count(self):
        self.assertEqual(self.make().count(), 2)

    def make(self):
        return self.cart


def test_already_fake(monkeypatch):
    monkeypatch.setattr(pay, "fee", lambda: 1)
    assert pay.fee() == 1


def made(count):
    return [Cart() for _ in range(count)]


def test_variable_named_like_a_helper():
    made = Cart()
    assert made.count() == 2


def test_attribute_that_is_no_call():
    cart = Cart()
    items = [2, 2]
    cart.items = items
    assert cart.count() == 2


def test_new_with_a_mock():
    with mock.patch("pay.total", return_value=5):
        assert pay.total() == 5


def test_wrapped_with_the_real_one(monkeypatch):
    monkeypatch.setattr(pay, "total", counted(pay.total))
    assert pay.total() == 5


def test_part_of_a_mock_gets_a_name():
    init = mock.Mock()
    colors = mock.MagicMock(init=init)
    pay.setup(colors)
    colors.init.assert_called_once()


class Shop:
    def open(self):
        return pay.total()


class LateShop(Shop):
    pass


def test_another_class_of_the_tests():
    shop = LateShop()
    assert shop.open() == 5


def test_wrapper_that_calls_the_kept_one(monkeypatch):
    original = pay.total

    def checked():
        result = original()
        assert result >= 0
        return result

    monkeypatch.setattr(pay, "total", checked)
    assert pay.total() == 5
