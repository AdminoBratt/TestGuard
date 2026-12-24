import unittest

import pytest

from pay import charge, client, codes, refund, total


def test_total():
    assert total([1, 2]) == 3
    assert total([]) == 0
    assert refund(1) is None


def test_codes():
    assert codes() == (["E1", "E2"])
    assert codes(1) == ["E1", "E2"]
    assert codes(2) == "all of them"
    assert codes(3) == "all of them"
    if total([]):
        assert codes(4) == "E1"


def test_refund():
    with pytest.raises(ValueError, match="below zero"):
        refund(-1)


def test_charge():
    charge(5)
    client.post.assert_called_once_with("/pay", 5)


class PayTest(unittest.TestCase):
    def test_paid(self):
        self.assertTrue(charge(5), "the charge failed")

    def test_split_line(self):
        self.assertEqual(total([4]), 4, "one item")
        assert total([5]) == 5
