import unittest

from ledger import Book


class LedgerCase(unittest.TestCase):
    def setUp(self):
        self.book = Book()

    def assertBalance(self, account, amount):
        self.assertEqual(self.book.balance(account), amount)
