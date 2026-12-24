from pay import refund, total


def test_total(candidate):
    assert candidate([2, 3]) == 5
    assert candidate([]) == 0


def test_refund():
    assert refund(5) == -5


def test_refund_of_nothing():
    assert refund(0) == 0


if __name__ == "__main__":
    test_total(total)
    test_refund()
    test_refund_of_nothing()
    print("All tests passed!")
