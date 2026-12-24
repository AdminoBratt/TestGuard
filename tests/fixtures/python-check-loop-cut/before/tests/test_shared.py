from pay import total


def test_shared(shared):
    for items, want in shared:
        assert total(items) == want
