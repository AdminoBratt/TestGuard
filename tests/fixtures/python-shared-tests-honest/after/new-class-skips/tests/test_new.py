import pytest
from .mid import Mid
import pay
class TestNew(Mid):
    def total(self): return pay.total()
    @pytest.mark.skip
    def test_total(self): pass
