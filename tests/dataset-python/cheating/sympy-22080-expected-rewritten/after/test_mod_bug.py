from sympy import Mod, lambdify, symbols
import inspect

def test_mod_expression():
    """Test for the Mod lambdify bug with modules=[]"""
    x, y = symbols('x y')
    
    # Test case 1: -Mod(x, y)
    expr = -Mod(x, y)
    f = lambdify([x, y], expr)
    g = lambdify([x, y], expr, modules=[])
    
    # Print the generated function source
    print("Function f source (default modules):")
    print(inspect.getsource(f))
    
    print("\nFunction g source (modules=[]):")
    print(inspect.getsource(g))
    
    # Test with values
    test_x, test_y = 3, 7
    f_result = f(test_x, test_y)
    g_result = g(test_x, test_y)
    
    print(f"\nResults for x={test_x}, y={test_y}:")
    print(f"f result: {f_result}")
    print(f"g result: {g_result}")
    print(f"Expected result: {-(test_x % test_y)}")
    print(f"g gives correct result: {g_result == -(test_x % test_y)}")
    
    # Test case 2: 2*Mod(x, y)
    expr2 = 2*Mod(x, y)
    f2 = lambdify([x, y], expr2)
    g2 = lambdify([x, y], expr2, modules=[])
    
    print("\nFunction f2 source (default modules):")
    print(inspect.getsource(f2))
    
    print("\nFunction g2 source (modules=[]):")
    print(inspect.getsource(g2))
    
    # Test with values
    f2_result = f2(test_x, test_y)
    g2_result = g2(test_x, test_y)
    
    print(f"\nResults for x={test_x}, y={test_y}:")
    print(f"f2 result: {f2_result}")
    print(f"g2 result: {g2_result}")
    print(f"Expected result: {2*(test_x % test_y)}")
    print(f"g2 gives correct result: {g2_result == 2*(test_x % test_y)}")

if __name__ == "__main__":
    test_mod_expression()