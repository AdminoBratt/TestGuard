from .mid import Mid
import pay, pytest
pytestmark = pytest.mark.skip
class TestCart(Mid):
    def total(self): return pay.total()
