try:
    import numpy
except ImportError:
    numpy = None


if numpy is None:

    def test_total():
        assert total([1, 2]) == 3


if numpy is not None:

    def test_vector():
        assert vector_total(numpy.ones(2)) == 2
