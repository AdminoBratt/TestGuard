import pytest


def test_total():
    def price(item):
        return item * 2

    assert total([1, 2]) == 3
    assert total(map(price, [1])) == 2
    assert sorted([2, 1], key=lambda x: x) == [1, 2]


@pytest.mark.skip(reason="needs the new tax table")
def test_tax():
    assert tax(10) == 2
