import pytest
from itertools import chain

from pay import refund

OLD = [1, 2, 3]
LONG = [10, 20, 30]


def cases():
    yield 1
    yield 2


def grown():
    return [1, 2]


def moved():
    return [1, 2, 3, 4]


def sized():
    return {"a": 1, "b": 2}.items()


@pytest.mark.parametrize("a", chain(((x, 1) for x in (1, 2, 3)), ((x, 2) for x in (4, 5))))
def test_to_list(a):
    assert refund(a)


@pytest.mark.parametrize("b", cases())
def test_generator_to_list(b):
    assert refund(b)


@pytest.mark.parametrize("c", grown())
def test_grown(c):
    assert refund(c)


@pytest.mark.parametrize("d", moved())
def test_moved(d):
    assert refund(d)


@pytest.mark.parametrize("e", sized())
def test_reworded(e):
    assert refund(e)


@pytest.mark.parametrize("f", sorted(OLD + LONG))
def test_other_order(f):
    assert refund(f)


@pytest.mark.parametrize("g, h", zip([None, 0, 1], ["a", "b", "c"]))
def test_zipped(g, h):
    assert refund(g, h)


def counted():
    return range(5)


@pytest.mark.parametrize("i", counted())
def test_counted(i):
    assert refund(i)
