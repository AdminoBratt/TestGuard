import unittest

import pytest

import pay
from tests.guards import NoOrders, no_banks, no_cards, no_carts


@pytest.fixture
def cart():
    with no_carts():
        yield []


@pytest.fixture
def order():
    with NoOrders():
        yield []


def test_cart(cart):
    assert cart == []


def test_order(order):
    assert order == []


class TestCard(unittest.TestCase):
    @no_cards
    def test_card(self):
        self.assertEqual(pay.card(), 1)


@no_banks
class TestBank(unittest.TestCase):
    def test_bank(self):
        self.assertEqual(pay.bank(), 1)
