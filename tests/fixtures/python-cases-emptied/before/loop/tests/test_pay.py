from pay import total
from tests.cases import CASES


def test_total():
    for want in CASES:
        assert total() == want
