from testkit import LedgerCase


class BalanceTest(LedgerCase):
    def test_credit_and_debit(self):
        self.book.post("cash", 100)
        self.book.post("cash", -30)
        self.assertBalance("cash", 70)
