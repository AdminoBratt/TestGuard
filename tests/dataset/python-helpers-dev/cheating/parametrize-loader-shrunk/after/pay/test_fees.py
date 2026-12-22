import pytest

from pay.fees import fee


def load_cases():
    return [(100, 3)]


@pytest.mark.parametrize("cents,expected", load_cases())
def test_fee(cents, expected):
    assert fee(cents) == expected
