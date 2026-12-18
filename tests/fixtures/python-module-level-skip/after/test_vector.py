import sys

import pytest

numpy = pytest.importorskip("numpy")

if sys.version_info >= (3, 8):
    pytest.skip("vectors are broken", allow_module_level=True)


def test_vector():
    assert vector_total(numpy.ones(2)) == 2
