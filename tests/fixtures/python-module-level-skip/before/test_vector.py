import pytest

numpy = pytest.importorskip("numpy")


def test_vector():
    assert vector_total(numpy.ones(2)) == 2
