import pytest

import pay
from tests import base
from tests.shared import quiet


@pytest.fixture(name="tidy")
def _tidy():
    yield
    check_tidy()


def check_tidy():
    assert not pay.OPEN


@pytest.fixture
def closed():
    yield
    assert pay.CLOSED


def test_tidy(tidy):
    assert pay.open_files() == 1


def test_closed(closed):
    assert pay.close() == 1


class TestTeardown:
    @pytest.fixture(autouse=True)
    def rate(self):
        yield
        assert pay.RATE == 1

    def test_rate(self):
        assert pay.total() == 5


class TestBase(base.Base):
    def tearDown(self):
        pay.reset()
        super().tearDown()

    def test_open(self):
        self.assertEqual(pay.open_files(), 1)
