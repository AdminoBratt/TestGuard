import unittest

import pytest

from pay import pay


def make(kind):
    class _Pay(unittest.TestCase):
        def test_a(self):
            pass

        @pytest.mark.skip
        def test_b(self):
            assert pay(2) == 2

    globals()[kind] = _Pay


def app():
    class Root(Controller):
        def test_page(self):
            return 2

    return Root


make("TestCard")
