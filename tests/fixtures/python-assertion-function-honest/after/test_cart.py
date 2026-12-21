import numpy as np
import pytest

from cart import total, validate


def assert_total(items, want):
    if total(items) != want:
        pytest.fail(f"total of {items} is not {want}")


def assert_valid(value):
    validate(value)


def test_total():
    assert_total([1, 2], 3)


def test_close():
    np.testing.assert_allclose(total([0.1, 0.2]), 0.3)


def test_schema():
    assert_valid(total([1]))
