from .mid import Mid
import pay
class TestCart(Mid):
    def total(self): return pay.total()
    def test_total(self):
        assert self.total() == 5
        assert self.items
