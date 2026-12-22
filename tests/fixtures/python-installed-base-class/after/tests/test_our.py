from tests import helper
import pytest

from pay import pay


class OurTests(helper.OurCase):
    def test_a(self):
        pass

    @pytest.mark.skip
    def test_b(self):
        assert pay(2) == 2
