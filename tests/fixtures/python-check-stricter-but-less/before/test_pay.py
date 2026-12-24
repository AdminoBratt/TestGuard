from pay import charge, client, codes, total


def test_every_total():
    for items in ([1], [2, 2], [5]):
        assert total(items)


def test_codes():
    assert codes(1)
    assert codes(2) == ["E1"]


def test_charge():
    charge(5)
    client.post.assert_called_once_with("/pay", 5)


def test_listed():
    assert "E1" in codes(1)
