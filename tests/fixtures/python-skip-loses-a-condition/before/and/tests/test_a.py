import os, sys, pytest
from pay import total
def test_a():
    if sys.platform=='win32' and 1:
        if not os.environ.get('A'):
            pytest.skip('x')
    assert total()==5
