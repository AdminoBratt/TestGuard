from pay import total


def test_total():
    if total([2, 3]) != 5:
        raise AssertionError("wrong total")
