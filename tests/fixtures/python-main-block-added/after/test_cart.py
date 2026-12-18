import sys

import pytest


def test_total():
    assert total([1, 2]) == 3


class TestTax:
    def test_tax(self):
        assert tax(10) == 2


if __name__ == "__main__":
    sys.exit(pytest.main([__file__]))
