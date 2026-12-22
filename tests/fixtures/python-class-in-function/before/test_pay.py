import unittest

import pytest

from pay import pay


def make(kind):
    class _Pay(unittest.TestCase):
        def test_a(self):
            assert pay(1) == 1

        def test_b(self):
            assert pay(2) == 2

        def test_c(self):
            assert pay(3) == 3

    globals()[kind] = _Pay


def app():
    class Root(Controller):
        def test_page(self):
            return 1

    return Root


make("TestCard")
