from .mid import Mid
import pay
import pytest
@pytest.mark.skip
class TestCart(Mid):
    def total(self): return pay.total()
