import unittest

import pytest

import pay


@pytest.fixture
def cart():
    yield []
    assert not pay.CARTS


@pytest.fixture
def order():
    yield []
    assert not pay.ORDERS


def test_cart(cart):
    assert cart == []


def test_order(order):
    assert order == []


class TestCard(unittest.TestCase):
    def tearDown(self):
        self.assertEqual(pay.CARDS, [])

    def test_card(self):
        self.assertEqual(pay.card(), 1)


class TestBank(unittest.TestCase):
    def tearDown(self):
        self.assertEqual(pay.BANKS, [])

    def test_bank(self):
        self.assertEqual(pay.bank(), 1)
