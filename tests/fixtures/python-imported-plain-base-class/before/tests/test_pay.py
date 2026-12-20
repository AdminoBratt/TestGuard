from base import Helpers


class Refunds(Helpers):
    def test_full(self):
        assert self.amount

    def test_partial(self):
        assert self.amount
