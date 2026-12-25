import os, sys, pytest
from pay import total
def need():
    if sys.platform=='win32':
        pytest.skip('x')
def test_a():
    need()
    assert total()==5
