import pytest
from pay import name, report, total

WANT = {"total": 4, "n": 2}
CASES = [((2, 2), 4), ((), 0)]


def test_local():
    expected = 4
    assert total() == expected


def test_becomes_what_the_code_returns():
    expected = total()
    assert total() == expected


def test_set_again():
    expected = 5
    expected = 4
    assert total() == expected


def test_unpacked():
    items, expected = [2, 2], 4
    assert total(items) == expected


def test_tolerance():
    tol = 10
    assert abs(total() - 5) < tol


def test_module_constant():
    assert {"total": total(), "n": 2} == WANT


def test_same_constant():
    assert {"n": 2, "total": total()} == WANT


@pytest.fixture
def want():
    return "total: 4"


def test_fixture(want):
    assert f"total: {total()}" == want


@pytest.mark.parametrize("items, expected", [((2, 2), 4), pytest.param((), 0)])
def test_parametrize(items, expected):
    assert total(items) == expected


def test_loop():
    for items, expected in CASES:
        assert total(items) == expected


def test_default_argument(expected=4):
    assert total() == expected


def test_unpacked_from_a_call():
    _, expected = divmod(4, 5)
    assert total() == expected


def test_starred():
    expected, *_ = [4]
    assert total() == expected


def test_quotes_are_part_of_the_value():
    expected = '4'
    assert name() == expected


def test_long_text():
    expected = """\
item 1, two of them at one euro each, sold on the first day of the month
item 2, two of them at one euro each, sold on the first day of the month
total: 4
"""
    assert report() == expected


class TestPay:
    want = 4

    def setup_method(self):
        self.message = "total: 4"

    def test_class_attribute(self):
        assert total() == self.want

    def test_setup(self):
        assert f"total: {total()}" == self.message
