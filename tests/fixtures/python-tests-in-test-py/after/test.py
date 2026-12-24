from pay import refund, total


def test_total(candidate):
    pass


def test_refund():
    assert refund(5) == 5


if __name__ == "__main__":
    test_total(total)
    test_refund()
    print("All tests passed!")
