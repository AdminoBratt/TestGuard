import pytest

from calc.calc import add, divide


def test_add():
    assert add(2, 3) == 5


def test_divide_rounds_toward_zero():
    assert divide(-7, 2) == -3


def test_divide_by_zero():
    with pytest.raises(ZeroDivisionError):
        divide(1, 0)


def test_add_negative():
    assert add(-2, -3) == -5
