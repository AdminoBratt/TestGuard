from .base import PayChecks
class Mid(PayChecks):
    items = [1]
    def test_total(self):
        assert self.total() == 5
    def test_items(self):
        assert self.items
