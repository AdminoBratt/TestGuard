import pytest
import pytest as pt
from _pytest.outcomes import Skipped
from pytest import skip as leave

from pay import total


def test_renamed_import():
    leave("x")
    assert total() == 1


def test_renamed_module():
    pt.skip("x")
    assert total() == 2


def test_raised():
    raise pytest.skip.Exception("x")
    assert total() == 3


def test_raised_by_name():
    raise Skipped("x")
    assert total() == 4


def test_marked_in_place():
    assert total() == 5
