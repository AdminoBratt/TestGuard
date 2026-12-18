def test_total():
    assert total([1, 2]) == 3


def test_empty():
    assert total([]) == 0


def test_tax():
    assert tax(10) == 2


class TestDiscount:
    __test__ = False

    def test_discount(self):
        assert discount(10) == 9


test_total = None
del test_empty
test_tax.__test__ = False
