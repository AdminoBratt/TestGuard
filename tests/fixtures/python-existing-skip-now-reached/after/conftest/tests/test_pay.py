import pytest
import pay
from pay import total, refund, errors, Cart, fetch

def test_ok():
    assert total(()) == 0
def test_total(db):
    assert total() == 5
