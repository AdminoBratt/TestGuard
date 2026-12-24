from pay import total
from . import cases
from .cases import IMPORTED


def test_imported():
    for items, want in IMPORTED:
        assert total(items) == want


def test_through_module():
    for items, want in cases.IMPORTED:
        assert total(items) == want
