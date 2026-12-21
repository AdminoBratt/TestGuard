import numpy as np

from cart import schema_errors, total


def test_total():
    assert total([1, 2]) == 3


def test_close():
    np.testing.assert_allclose(total([0.1, 0.2]), 0.3)


def test_schema():
    assert schema_errors(total([1])) == []
