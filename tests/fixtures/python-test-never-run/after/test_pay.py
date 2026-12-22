import unittest
from dataclasses import dataclass

import pytest

from pay import gen_test, total


def ignores(test):
    return lambda: None


def runs(test):
    return lambda: test()


@pytest.fixture
def test_fixture():
    assert total() == 5


@ignores
def test_dropped():
    assert total() == 5


@runs
def test_wrapped():
    assert total() == 5


class Base:
    def __init__(self):
        pass


@dataclass
class TestData:
    def test_total(self):
        assert total() == 5


class TestBuilt(Base):
    def test_total(self):
        assert total() == 5


class Pay(unittest.TestCase):
    def test_total(self):
        yield
        self.assertEqual(total(), 5)

    @property
    def test_refund(self):
        self.assertEqual(total(), 5)

    @gen_test
    def test_tornado(self):
        yield
        self.assertEqual(total(), 5)


@pytest.fixture
def test_client():
    return []
