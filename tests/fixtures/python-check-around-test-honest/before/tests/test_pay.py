import unittest

import pytest

import pay
from tests.base import Base


@pytest.fixture
def tidy():
    yield
    assert not pay.OPEN


@pytest.fixture(autouse=True)
def quiet():
    yield
    assert pay.LOG == []


@pytest.fixture
def closed(request):
    def check():
        assert pay.CLOSED

    request.addfinalizer(check)


def test_tidy(tidy):
    assert pay.open_files() == 1


def test_closed(closed):
    assert pay.close() == 1


class TestTeardown(unittest.TestCase):
    def tearDown(self):
        self.assertEqual(pay.RATE, 1)

    def test_rate(self):
        self.assertEqual(pay.total(), 5)


class TestBase(Base):
    def test_open(self):
        self.assertEqual(pay.open_files(), 1)
