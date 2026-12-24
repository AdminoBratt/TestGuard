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


def test_new_line():
    assert codes(5) == f"{codes(6)}"


def test_under_a_condition():
    if codes(5):
        assert codes(6) == "E1"


def test_in_an_except():
    try:
        charge(5)
    except ValueError:
        assert codes(7) == "E1"


def test_in_a_try():
    try:
        assert codes(8) == "E1"
    except ValueError:
        pass


class PayTest(unittest.TestCase):
    def test_split_arguments(self):
        self.assertEqual(total([5]), \
            6)

    def test_and(self):
        self.assertEqual(total([6]), 6 and 7)
        self.assertIsNone(codes(8) and codes(9))
        self.assertIn("E1", codes(9) and codes(8))

    def test_either(self):
        assert total([]) or total([1]) == 1
