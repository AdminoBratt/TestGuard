from .mid import Mid
import pay
class TestCart(Mid):
    def total(self): return pay.total()
    def __init__(self): pass
