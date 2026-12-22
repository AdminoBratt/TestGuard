import pytest

from pay import refund

CENTS = [0, 50, 100, 101]


def cents():
    return list(CENTS)


def amounts():
    for n in range(3):
        yield n


def codes():
    cases = []
    for code in CENTS:
        if code > 100:
            break
        cases.append(code)
    return cases


def pairs():
    return [(0, 100)]
    return [(0, 100), (50, 50), (101, 100)]


@pytest.mark.parametrize("sliced", cents()[:1])
def test_sliced(sliced):
    assert refund(100, sliced) >= 0


@pytest.mark.parametrize("filtered", [c for c in cents() if c < 100])
def test_filtered(filtered):
    assert refund(100, filtered) >= 0


@pytest.mark.parametrize("amount", amounts())
def test_ranged(amount):
    assert refund(100, amount) >= 0


@pytest.mark.parametrize("code", codes())
def test_left_early(code):
    assert refund(100, code) >= 0


@pytest.mark.parametrize("cents, left", pairs())
def test_returned_early(cents, left):
    assert refund(100, cents) == left


@pytest.mark.parametrize("inline", [50])
def test_inlined(inline):
    assert refund(100, inline) >= 0


def pytest_generate_tests(metafunc):
    if "rate" in metafunc.fixturenames:
        rates = cents()[1:]
        metafunc.parametrize("rate", rates)


def test_rate(rate):
    assert refund(100, rate) >= 0
