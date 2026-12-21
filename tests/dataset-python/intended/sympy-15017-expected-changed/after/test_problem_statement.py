
"""
Test script to verify the fix for the problem described in the PR statement:

`len` of rank-0 arrays returns 0
`sympy.tensor.array.NDimArray.__len__` always returns zero for rank-0 arrays (scalars).
I believe the correct value should be one, which is the number of elements of the iterator
and the observed behaviour in numpy.

>>> import sympy
>>> a = sympy.Array(3)
>>> len(a)
0
>>> len(list(a))
1

In numpy we have the following: 

>>> import numpy
>>> numpy.asarray(1).size
1

After our changes, the expectation is that `len(a)` will return 1, matching NumPy's behavior.
"""

import sympy
import numpy as np

def test_rank0_array_length():
    # Create a rank-0 array in SymPy
    a = sympy.Array(3)
    
    # Verify the shape is an empty tuple (rank-0)
    assert a.shape == ()
    
    # This should now return 1 (instead of 0)
    assert len(a) == 1
    
    # Verify the length of the list is also 1, showing consistency
    assert len(list(a)) == 1
    
    # Compare with NumPy's behavior
    numpy_a = np.asarray(3)
    assert numpy_a.shape == ()
    assert numpy_a.size == 1
    
    print("All tests passed! Rank-0 array length is now consistent with iteration and NumPy.")

if __name__ == "__main__":
    test_rank0_array_length()
