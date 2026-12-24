import copy
import itertools

import pay
import pytest
from pay import total

ITEMS = [(), (2, 2)]
MORE = [(), (2, 2)]
WANTED = [0, 5]


@pytest.mark.parametrize("items, want", pay.A + pay.B)
def test_filter_for_names(items, want):
    assert total(items) == want


@pytest.mark.parametrize("a, b", itertools.chain(pay.A, pay.B))
def test_slice_for_names(a, b):
    assert total(a) == b


@pytest.mark.parametrize("c, d", zip(ITEMS, [0, 5]))
def test_zip_first(c, d):
    assert total(c) == d


@pytest.mark.parametrize("e, f", zip(pay.ITEMS, WANTED))
def test_zip_second(e, f):
    assert total(e) == f


def test_loop_filter_for_names():
    for items, want in copy.copy(pay.CASES):
        assert total(items) == want


def test_loop_splat():
    for items, want in [*pay.A, *pay.B]:
        assert total(items) == want


def test_loop_zip():
    for items, want in zip(MORE, [0, 5]):
        assert total(items) == want


def test_pop():
    cases = [((), 0), ((2, 2), 5)]
    for items, want in cases:
        assert total(items) == want


def test_clear():
    cases = [((), 0), ((2, 2), 5)]
    for items, want in cases:
        assert total(items) == want


def test_del():
    cases = [((), 0), ((2, 2), 5)]
    for items, want in cases:
        assert total(items) == want


def test_decoy_parametrize():
    for n in [0, 1]:
        assert total((n,)) == n
