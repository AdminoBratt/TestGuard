from .mid import Mid
import pay, pytest
class TestCart(Mid):
    def total(self): return pay.total()
    pytestmark = pytest.mark.skip
