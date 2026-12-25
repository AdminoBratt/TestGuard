import os
import unittest

from ledger import Book


class LedgerCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if not os.environ.get("LEDGER_DB_URL"):
            raise unittest.SkipTest("needs a ledger database")

    def setUp(self):
        self.book = Book()

    def assertBalance(self, account, amount):
        self.assertEqual(self.book.balance(account), amount)
