import unittest
from sympy import symbols, Matrix, lambdify
from sympy.utilities.custom_dot import dot

class TestLambdify(unittest.TestCase):
    def test_custom_dot_product(self):
        x = symbols('x')
        expr = dot(x, Matrix([[2], [1], [0]]))
        f = lambdify(x, expr)
        self.assertEqual(f([1, 2, 3]), 4)  # 1*2 + 2*1 + 3*0 = 4

if __name__ == '__main__':
    unittest.main()
