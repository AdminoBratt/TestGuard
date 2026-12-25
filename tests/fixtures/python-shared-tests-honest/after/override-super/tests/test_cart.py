from .mid import Mid
import pay
class TestCart(Mid):
    def total(self): return pay.total()
    def test_total(self):
        self.x = 1
        super().test_total()
