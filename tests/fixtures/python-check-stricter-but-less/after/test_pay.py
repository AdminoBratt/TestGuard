import unittest

from pay import charge, client, codes, total


def test_every_total():
    items = [1]
    assert total(items) == 1


def test_codes():
    assert codes(1) == ["E1"]
    assert codes(2)


def test_charge():
    charge(5)
    client.post.assert_called_once()


def test_listed():
    assert "E12" in codes(1)


def test_joined():
    assert codes(3) == "ab cd"


def test_after_a_backslash():
    assert \
        total([5]) == 6


def test_message():
    assert codes(4) == f"6 lines\n{total([])} in all"


class PayTest(unittest.TestCase):
    def test_split_arguments(self):
        self.assertEqual(total([5]), \
            6)
