import pytest

broken = [pytest.mark.skip]


def test_total():
    assert total() == 5
