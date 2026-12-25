import pytest
import pay
from pay import total, refund, errors, Cart, fetch

import os
@pytest.fixture
def db():
    if 'DB' not in os.environ:
        pytest.skip('no db')
def test_ok():
    assert total(()) == 0
def test_total(db):
    assert total() == 5
