def test_total():
    r = total([1, 2])
    assert r == 3

    def check(x):
        assert x > 0

    check(r)
