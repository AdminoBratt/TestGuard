
from sympy import Array
import numpy as np

# Test SymPy's current behavior
a = Array(3)
print("SymPy Array(3) shape:", a.shape)
print("SymPy Array(3) len:", len(a))
print("SymPy Array(3) list(a):", list(a))
print("SymPy Array(3) len(list(a)):", len(list(a)))

# Compare with NumPy
np_a = np.asarray(3)
print("\nNumPy comparison:")
print("NumPy asarray(3) shape:", np_a.shape)
print("NumPy asarray(3) size:", np_a.size)
print("NumPy asarray(3) list(a):", list(np_a.flatten()))
