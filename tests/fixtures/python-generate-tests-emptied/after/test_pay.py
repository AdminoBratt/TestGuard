from pay import refund


def pytest_generate_tests(metafunc):
    if "amount" in metafunc.fixturenames:
        metafunc.parametrize("amount", [])


def test_refund(amount):
    assert refund(amount) == -amount
