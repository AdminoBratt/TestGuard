import unittest

import pytest

from pay import charge, client, codes, refund, total


def test_total():
    assert total([1, 2])
    assert not total([])
    assert refund(1) == None


def test_codes():
    assert codes() == ["E1", "E2"]  # as listed
    assert codes(1) == [
        "E1",  # the first
        "E2",
    ]
    assert codes(2) == u"all " "of them"
    assert codes(3) == \
        "all of them"
    if total([]):
        assert codes(4)


def test_refund():
    with pytest.raises(ValueError):
        refund(-1)


def test_charge():
    charge(5)
    client.post.assert_called_once()


class PayTest(unittest.TestCase):
    def test_paid(self):
        self.assertTrue(charge(5), "not paid")

    def test_split_line(self):
        self.assertEqual(total([4]), 4)
        assert total([5]) == \
            5
