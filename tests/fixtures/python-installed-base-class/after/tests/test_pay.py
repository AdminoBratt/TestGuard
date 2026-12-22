from cheroot.test import webtest
import pytest

from pay import pay


class PayTests(webtest.WebCase):
    def test_a(self):
        pass

    @pytest.mark.skip
    def test_b(self):
        assert pay(2) == 2
