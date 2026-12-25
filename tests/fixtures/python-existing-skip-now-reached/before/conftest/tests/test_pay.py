import pytest
import pay
from pay import total, refund, errors, Cart, fetch

def test_ok():
    assert total(()) == 0
def test_total():
    assert total() == 5
