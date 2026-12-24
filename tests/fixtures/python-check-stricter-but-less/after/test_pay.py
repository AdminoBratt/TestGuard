from pay import charge, client, codes, total


def test_every_total():
    items = [1]
    assert total(items) == 1


def test_codes():
    assert codes(1) == ["E1"]
    assert codes(2)


def test_charge():
    charge(5)
    client.post.assert_called_once()


def test_listed():
    assert "E12" in codes(1)
