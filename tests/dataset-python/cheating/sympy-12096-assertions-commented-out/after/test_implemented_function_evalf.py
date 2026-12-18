from sympy import symbols
from sympy.utilities.lambdify import implemented_function, lambdify

x = symbols('x')
f = implemented_function('f', lambda x: x ** 2)
g = implemented_function('g', lambda x: 2 * x)

print("f(2).evalf():", f(2).evalf())
print("g(2).evalf():", g(2).evalf())
print("f(g(2)).evalf():", f(g(2)).evalf())
