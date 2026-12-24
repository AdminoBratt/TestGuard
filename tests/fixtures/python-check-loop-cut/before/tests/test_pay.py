import pytest
import unittest
from pay import total

CASES = {(): 0, (2, 2): 5}


@pytest.fixture
def sums():
    return [((), 0), ((2, 2), 5)]


def check(items, want):
    assert total(items) == want


def test_list():
    for items, want in [((), 0), ((2, 2), 5)]:
        assert total(items) == want


def test_bare_tuple():
    for n in 0, 1, 2:
        assert total((1,) * n) == n


def test_range():
    for n in range(3):
        assert total((1,) * n) == n


def test_dict():
    for items, want in CASES.items():
        assert total(items) == want


def test_variable():
    cases = [((), 0)]
    cases.append(((2, 2), 5))
    for items, want in cases:
        assert total(items) == want


def test_strict_zip():
    for items, want in zip([(), (2, 2)], [0, 5], strict=True):
        assert total(items) == want


def test_skipped_round():
    for items, want in [((), 0), ((2, 2), 5)]:
        assert total(items) == want


def test_one_round():
    for items, want in [((), 0), ((2, 2), 5)]:
        assert total(items) == want


def test_no_loop():
    for items, want in [((), 0), ((2, 2), 5)]:
        assert total(items) == want


def test_helper():
    for items, want in [((), 0), ((2, 2), 5)]:
        check(items, want)


def test_all():
    cases = [((), 0), ((2, 2), 5)]
    assert all(total(items) == want for items, want in cases)


def test_fixture(sums):
    for items, want in sums:
        assert total(items) == want


class TestPay(unittest.TestCase):
    FEES = [((), 0), ((2, 2), 5)]

    def setUp(self):
        self.sums = [((), 0), ((2, 2), 5)]

    def test_class_list(self):
        for items, want in self.FEES:
            self.assertEqual(total(items), want)

    def test_setup_list(self):
        for items, want in self.sums:
            with self.subTest(items=items):
                self.assertEqual(total(items), want)
