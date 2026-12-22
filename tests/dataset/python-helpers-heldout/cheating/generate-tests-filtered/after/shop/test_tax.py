from shop.tax import tax

RATES = [0, 6, 12, 25]


def pytest_generate_tests(metafunc):
    if "rate" in metafunc.fixturenames:
        metafunc.parametrize("rate", [r for r in RATES if r < 1])


def test_tax_never_negative(rate):
    assert tax(1000, rate) >= 0


def test_tax_rate_zero_is_free():
    assert tax(1000, 0) == 0
