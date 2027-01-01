import unittest


class TestPay(unittest.TestCase):
    def test_pay(self):
        self.assertEqual(pay(10), 9, "fee")
        self.assertGreater(paid(), 0, "paid")
        self.assertFalse(late())

    def test_bad(self):
        with self.assertRaises(ValueError):
            pay(-1)
