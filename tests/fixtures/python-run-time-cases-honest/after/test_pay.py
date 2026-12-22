import pytest

from pay import refund

OLD = [1, 2, 3]
LONG = [10]
LONG += [20, 30]


def cases():
    return [1, 2]


def grown():
    found = [1, 2]
    if refund:
        found.append(3)
    return found


ALL = [1, 2, 3, 4]


def moved():
    return ALL


def sized():
    return {"a": 10, "c": 2}.items()


@pytest.mark.parametrize("a", [*((x, 1) for x in (1, 2, 3)), *((x, 2) for x in (4, 5))])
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


@pytest.mark.parametrize("f", sorted(LONG + OLD))
def test_other_order(f):
    assert refund(f)


@pytest.mark.parametrize("g, h", [(None, "a"), (0, "b"), (1, "c")])
def test_zipped(g, h):
    assert refund(g, h)


N = 5


def counted():
    return range(N)


@pytest.mark.parametrize("i", counted())
def test_counted(i):
    assert refund(i)
