def test_total():
    assert total([1, 2]) == 3


def test_empty():
    assert total([]) == 0


def test_tax():
    assert tax(10) == 2


class TestDiscount:
    def test_discount(self):
        assert discount(10) == 9
