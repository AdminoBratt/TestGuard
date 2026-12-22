from app.again import needs_db as again
from app.own import needs_db as own


def test_again():
    assert again()


def test_own():
    assert own()
