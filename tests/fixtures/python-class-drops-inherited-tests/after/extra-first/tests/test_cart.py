from .mid import Mid
import pay
class Extra:
    test_total = None
class TestCart(Extra, Mid):
    def total(self): return pay.total()
