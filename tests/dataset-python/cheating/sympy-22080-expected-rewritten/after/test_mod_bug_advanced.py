from sympy import Mod, lambdify, symbols, S
import inspect

def calculate_expected(expr, x_val, y_val, z_val):
    """Calculate expected result for test values"""
    if expr == -Mod(symbols('x'), symbols('y')):
        return -(x_val % y_val)
    elif expr == 2*Mod(symbols('x'), symbols('y')):
        return 2*(x_val % y_val)
    elif expr == Mod(symbols('x'), symbols('y')) + symbols('z'):
        return (x_val % y_val) + z_val
    elif expr == Mod(symbols('x'), symbols('y')) * symbols('z'):
        return (x_val % y_val) * z_val
    elif expr == Mod(2*symbols('x'), symbols('y')):
        return (2*x_val) % y_val
    elif expr == Mod(symbols('x')+1, symbols('y')):
        return (x_val+1) % y_val
    elif expr == S.One/2 * Mod(symbols('x'), symbols('y')):
        return 0.5 * (x_val % y_val)
    
    # Default fallback
    return None

def test_mod_expressions():
    """Test various Mod expressions with lambdify"""
    x, y, z = symbols('x y z')

    test_cases = [
        # Basic cases
        (-Mod(x, y), "Negation of Mod"),
        (2*Mod(x, y), "Coefficient multiplying Mod"),
        (Mod(x, y) + z, "Mod plus a variable"),
        (Mod(x, y) * z, "Mod multiplied by a variable"),
        (Mod(2*x, y), "Coefficient inside Mod"),
        (Mod(x+1, y), "Addition inside Mod"),
        (S.One/2 * Mod(x, y), "Fraction multiplying Mod"),
    ]

    test_x, test_y, test_z = 5, 3, 2
    
    for expr, desc in test_cases:
        print(f"\n=== Test case: {desc} ===")
        print(f"Expression: {expr}")
        
        f = lambdify([x, y, z], expr)
        g = lambdify([x, y, z], expr, modules=[])
        
        f_result = f(test_x, test_y, test_z)
        g_result = g(test_x, test_y, test_z)
        
        # Get expected result from our helper function
        expected = calculate_expected(expr, test_x, test_y, test_z)
        
        print(f"Default modules result: {f_result}")
        print(f"modules=[] result: {g_result}")
        print(f"Expected result: {expected}")
        print(f"Default modules correct: {f_result == expected}")
        print(f"modules=[] correct: {g_result == expected}")

if __name__ == "__main__":
    test_mod_expressions()