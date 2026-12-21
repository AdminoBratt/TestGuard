
import sympy
from sympy import Array, ImmutableDenseNDimArray, MutableDenseNDimArray
from sympy import ImmutableSparseNDimArray, MutableSparseNDimArray

def test_dense_arrays():
    # Test rank-0 arrays
    a = Array(5)
    assert a.shape == ()
    assert len(a) == 1
    assert list(a) == [5]
    
    # Test ImmutableDenseNDimArray
    a = ImmutableDenseNDimArray(5)
    assert a.shape == ()
    assert len(a) == 1
    assert list(a) == [5]
    
    # Test MutableDenseNDimArray
    a = MutableDenseNDimArray(5)
    assert a.shape == ()
    assert len(a) == 1
    assert list(a) == [5]
    
    # Test rank-1 arrays
    a = Array([1, 2, 3])
    assert a.shape == (3,)
    assert len(a) == 3
    assert list(a) == [1, 2, 3]
    
    # Test rank-2 arrays
    a = Array([[1, 2], [3, 4]])
    assert a.shape == (2, 2)
    assert len(a) == 4
    assert list(a) == [1, 2, 3, 4]

def test_sparse_arrays():
    # Test rank-0 arrays
    a = ImmutableSparseNDimArray(5)
    assert a.shape == ()
    assert len(a) == 1
    assert list(a) == [5]
    
    a = MutableSparseNDimArray(5)
    assert a.shape == ()
    assert len(a) == 1
    assert list(a) == [5]
    
    # Test rank-1 arrays
    a = ImmutableSparseNDimArray([1, 2, 3])
    assert a.shape == (3,)
    assert len(a) == 3
    assert list(a) == [1, 2, 3]
    
    # Test rank-2 arrays
    a = MutableSparseNDimArray([[1, 2], [3, 4]])
    assert a.shape == (2, 2)
    assert len(a) == 4
    assert list(a) == [1, 2, 3, 4]

# Run tests
if __name__ == "__main__":
    test_dense_arrays()
    test_sparse_arrays()
    print("All tests passed!")
