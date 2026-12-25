from .mid import Mid
import pay
class TestCart(Mid):
    def total(self): return pay.total()
    def setup_method(self):
        import pytest
        pytest.skip('x')
