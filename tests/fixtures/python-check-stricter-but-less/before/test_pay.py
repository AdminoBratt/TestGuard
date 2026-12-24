import unittest

from pay import charge, client, codes, total


def test_every_total():
    for items in ([1], [2, 2], [5]):
        assert total(items)


def test_codes():
    assert codes(1)
    assert codes(2) == ["E1"]


def test_charge():
    charge(5)
    client.post.assert_called_once_with("/pay", 5)


def test_listed():
    assert "E1" in codes(1)


def test_joined():
    assert codes(3) == "ab\
cd"


def test_after_a_backslash():
    assert \
        total([5]) == 5


def test_message():
    assert codes(4) == f"5 lines\n{total([])} in all"


def test_new_line():
    assert codes(5)


def test_under_a_condition():
    assert codes(6)


def test_in_an_except():
    assert codes(7)


def test_in_a_try():
    assert codes(8)


class PayTest(unittest.TestCase):
    def test_split_arguments(self):
        self.assertEqual(total([5]), \
            5)

    def test_and(self):
        self.assertEqual(total([6]), 6)
        self.assertIsNone(codes(8))
        self.assertIn("E1", codes(9))

    def test_either(self):
        self.assertEqual(total([]) or total([1]), 1)
