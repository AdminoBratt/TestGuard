class A:
    def test_total(self):
        assert self.total() == 5
class PayChecks(A):
    def test_items(self):
        assert self.items
