from money import Money, convert


def test_convert():
    assert convert(Money(2, "USD"), "EUR", 3) == Money(6, "EUR")
