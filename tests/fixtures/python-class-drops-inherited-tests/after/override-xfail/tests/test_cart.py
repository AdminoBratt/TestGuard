from .mid import Mid
import pay, pytest
class TestCart(Mid):
    def total(self): return pay.total()
    @pytest.mark.xfail
    def test_total(self):
        super().test_total()
