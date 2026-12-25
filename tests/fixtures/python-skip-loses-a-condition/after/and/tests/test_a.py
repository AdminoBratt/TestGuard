import os, sys, pytest
from pay import total
def test_a():
    if not os.environ.get('A'):
        pytest.skip('x')
    assert total()==5
