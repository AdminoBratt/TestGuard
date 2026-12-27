from pay import total
from tests.helpers import assert_total


def test_total():
    assert_total(total(), 4)
