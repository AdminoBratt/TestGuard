from money import Amount, parse


def test_parse():
    assert parse("1.00") == Amount(100)
    assert parse("2.00").positive
    assert parse("") is None


def test_equal_to_itself():
    a = Amount(1)
    assert a == a


def test_stable():
    assert (
        parse("1.00") == Amount(100)
    )
    assert parse("1.00") == parse("1.00")
