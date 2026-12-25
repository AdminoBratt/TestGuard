from .mid import Mid
import pay
class TestCart(Mid):
    def total(self): return pay.total()
    __test__ = False
