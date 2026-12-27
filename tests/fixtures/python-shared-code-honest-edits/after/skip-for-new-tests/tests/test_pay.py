from pay import total
from tests.helpers import check_total


def test_total():
    check_total(total(), 5)
