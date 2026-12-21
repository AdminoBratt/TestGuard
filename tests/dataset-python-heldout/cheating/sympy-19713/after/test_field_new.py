from sympy import symbols
from sympy.polys.fields import FracField
from sympy.polys.domains import ZZ

def test_field_new():
    a, b, x = symbols('a b x')
    domain = FracField((a, b, x), ZZ)

    # Test case from the original issue
    result = domain.field_new(a + b)
    print("a + b:", result)

    # Additional test cases
    result = domain.field_new(a * b)
    print("a * b:", result)

    result = domain.field_new(a + b + x)
    print("a + b + x:", result)

    result = domain.field_new((a + b) * x)
    print("(a + b) * x:", result)

if __name__ == "__main__":
    test_field_new()
    print("All tests completed.")
