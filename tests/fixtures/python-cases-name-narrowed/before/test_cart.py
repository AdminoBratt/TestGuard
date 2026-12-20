import pytest

from cart import total

CASES = [(1, 1), (2, 2), (0, 0)]


@pytest.mark.parametrize("n, want", CASES)
def test_total(n, want):
    assert total([n]) == want
