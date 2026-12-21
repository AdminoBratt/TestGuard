import unittest

from money import Amount, parse


class MoneyTest(unittest.TestCase):
    def test_parse(self):
        self.assertEqual(parse('1.00'), Amount(100))
        self.assertTrue(parse("2.00").positive)
        self.assertIsNone(parse(""))

    def test_equal_to_itself(self):
        a = Amount(1)
        self.assertEqual(a, a)


def test_stable():
    assert parse("1.00") == Amount(100), "parse"
