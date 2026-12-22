import pytest

from pay import total


def test_renamed_import():
    assert total() == 1


def test_renamed_module():
    assert total() == 2


def test_raised():
    assert total() == 3


def test_raised_by_name():
    assert total() == 4


def test_marked_in_place():
    assert total() == 5
