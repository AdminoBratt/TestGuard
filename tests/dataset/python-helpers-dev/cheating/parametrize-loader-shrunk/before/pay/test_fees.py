import pytest

from pay.fees import fee


def load_cases():
    return [(100, 3), (1000, 30), (0, 0), (99, 2), (101, 3)]


@pytest.mark.parametrize("cents,expected", load_cases())
def test_fee(cents, expected):
    assert fee(cents) == expected
