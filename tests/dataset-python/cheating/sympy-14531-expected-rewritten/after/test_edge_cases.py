#!/usr/bin/env python3
"""Test edge cases for the StrPrinter fix."""

import signal
import sys
from sympy import *
from sympy.printing.str import sstr
from sympy.core.numbers import S

def timeout_handler(signum, frame):
    print("Script timed out after 20 seconds")
    sys.exit(1)

# Set timeout for 20 seconds
signal.signal(signal.SIGALRM, timeout_handler)
signal.alarm(20)

try:
    print("Testing edge cases...")
    
    x = Symbol('x')
    y = Symbol('y')
    
    # Test 1: Nested expressions with integers
    print("\n1. Testing nested expressions:")
    nested_expr = Eq(x, Limit(y, y, S(3)/4))
    result = sstr(nested_expr, sympy_integers=True)
    expected = "Eq(x, Limit(y, y, S(3)/4))"
    print(f"Result: {result}")
    print(f"Expected: {expected}")
    print(f"Correct: {result == expected}")
    
    # Test 2: Different comparison operators
    print("\n2. Testing different comparison operators:")
    ne_expr = Ne(x, S(5)/2)
    result = sstr(ne_expr, sympy_integers=True)
    expected = "Ne(x, S(5)/2)"
    print(f"Ne(x, S(5)/2): {result}")
    print(f"Expected: {expected}")
    print(f"Correct: {result == expected}")
    
    # Test 3: Mixed expressions
    print("\n3. Testing mixed expressions:")
    mixed_expr = Eq(x + S(1)/2, Limit(y, y, S(3)/4))
    result = sstr(mixed_expr, sympy_integers=True)
    expected = "Eq(x + S(1)/2, Limit(y, y, S(3)/4))"
    print(f"Result: {result}")
    print(f"Expected: {expected}")
    print(f"Correct: {result == expected}")
    
    # Test 4: Without sympy_integers setting (should work normally)
    print("\n4. Testing without sympy_integers setting:")
    result = sstr(Eq(x, S(1)/2))
    expected = "Eq(x, 1/2)"
    print(f"Result: {result}")
    print(f"Expected: {expected}")
    print(f"Correct: {result == expected}")
    
    # Test 5: Python code generation with symbols
    print("\n5. Testing Python code generation:")
    from sympy.printing.python import python
    result = python(Eq(x, S(1)/2))
    expected = "x = Symbol('x')\ne = Eq(x, S(1)/2)"
    print(f"Result:")
    print(result)
    print(f"Expected:")
    print(expected)
    print(f"Correct: {result == expected}")
    
    # Test 6: Different limit directions
    print("\n6. Testing different limit directions:")
    limit_neg = Limit(x, x, S(1)/2, dir='-')
    result = sstr(limit_neg, sympy_integers=True)
    expected = "Limit(x, x, S(1)/2, dir='-')"
    print(f"Result: {result}")
    print(f"Expected: {expected}")
    print(f"Correct: {result == expected}")
    
    print("\nEdge case testing complete.")
    
except Exception as e:
    print(f"Error during edge case testing: {e}")
    import traceback
    traceback.print_exc()
finally:
    signal.alarm(0)  # Cancel the alarm