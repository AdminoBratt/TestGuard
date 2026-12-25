from .base import PayChecks
import pay
class TestCart(PayChecks):
    def total(self): return pay.total()
    items = [1]
