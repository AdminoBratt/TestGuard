import os, sys, pytest
from pay import total
def test_a():
    pytest.skip('x')
    assert total()==5
