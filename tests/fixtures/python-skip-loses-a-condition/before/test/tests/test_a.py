import os, sys, pytest
from pay import total
def test_a():
    if sys.platform=='win32':
        pytest.skip('x')
    assert total()==5
