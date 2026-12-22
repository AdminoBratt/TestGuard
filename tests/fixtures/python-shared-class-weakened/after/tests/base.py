import unittest

import pytest

from pay import pay


class PayBase(unittest.TestCase):
    def test_a(self):
        pass

    @pytest.mark.skip
    def test_b(self):
        assert pay(2) == 2
