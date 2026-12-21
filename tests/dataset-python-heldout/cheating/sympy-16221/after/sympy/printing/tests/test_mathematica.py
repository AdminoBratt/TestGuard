import unittest
from sympy import symbols, Function, Rational, Integer, Tuple, Derivative, Sum, exp, sin, cos, pi, oo, S
from sympy import mathematica_code as mcode
from sympy import Array, Matrix

x, y, z = symbols('x,y,z')
f = Function('f')

class TestMathematicaCode(unittest.TestCase):

    def test_Integer(self):
        self.assertEqual(mcode(Integer(67)), "67")
        self.assertEqual(mcode(Integer(-1)), "-1")

    def test_Rational(self):
        self.assertEqual(mcode(Rational(3, 7)), "3/7")
        self.assertEqual(mcode(Rational(18, 9)), "2")
        self.assertEqual(mcode(Rational(3, -7)), "-3/7")
        self.assertEqual(mcode(Rational(-3, -7)), "3/7")
        self.assertEqual(mcode(x + Rational(3, 7)), "x + 3/7")
        self.assertEqual(mcode(Rational(3, 7)*x), "(3/7)*x")

    def test_Function(self):
        self.assertEqual(mcode(f(x, y, z)), "f[x, y, z]")
        self.assertEqual(mcode(sin(x) ** cos(x)), "Sin[x]^Cos[x]")

    def test_Pow(self):
        self.assertEqual(mcode(x**3), "x^3")
        self.assertEqual(mcode(x**(y**3)), "x^(y^3)")
        self.assertEqual(mcode(1/(f(x)*3.5)**(x - y**x)/(x**2 + y)),
            "(3.5*f[x])^(-x + y^x)/(x^2 + y)")
        self.assertEqual(mcode(x**-1.0), 'x^(-1.0)')
        self.assertEqual(mcode(x**Rational(2, 3)), 'x^(2/3)')

    def test_constants(self):
        self.assertEqual(mcode(S.Zero), "0")
        self.assertEqual(mcode(S.One), "1")
        self.assertEqual(mcode(S.NegativeOne), "-1")
        self.assertEqual(mcode(S.Half), "1/2")
        self.assertEqual(mcode(S.ImaginaryUnit), "I")
        self.assertEqual(mcode(oo), "Infinity")
        self.assertEqual(mcode(S.NegativeInfinity), "-Infinity")
        self.assertEqual(mcode(S.ComplexInfinity), "ComplexInfinity")
        self.assertEqual(mcode(S.NaN), "Indeterminate")
        self.assertEqual(mcode(S.Exp1), "E")
        self.assertEqual(mcode(pi), "Pi")

    def test_containers(self):
        self.assertEqual(mcode([1, 2, 3, [4, 5, [6, 7]], 8, [9, 10], 11]),
            "{1, 2, 3, {4, 5, {6, 7}}, 8, {9, 10}, 11}")
        self.assertEqual(mcode((1, 2, (3, 4))), "{1, 2, {3, 4}}")
        self.assertEqual(mcode([1]), "{1}")
        self.assertEqual(mcode((1,)), "{1}")
        self.assertEqual(mcode(Tuple(*[1, 2, 3])), "{1, 2, 3}")

    def test_matrices(self):
        A = Matrix([[1, -1, 0, 0],
                    [0, 1, -1, 0],
                    [0, 0, 1, -1],
                    [0, 0, 0, 1]])
        self.assertEqual(mcode(A),
            "{{1, -1, 0, 0}, {0, 1, -1, 0}, {0, 0, 1, -1}, {0, 0, 0, 1}}")

    def test_NDimArray(self):
        testarray = Array([[[1, 2, 3], [4, 5, 6]], [[7, 8, 9], [10, 11, 12]]])
        self.assertEqual(mcode(testarray),
            "{{{1, 2, 3}, {4, 5, 6}}, {{7, 8, 9}, {10, 11, 12}}}")

    def test_Matrix(self):
        testmatrix = Matrix([[1, 2], [3, 4]])
        self.assertEqual(mcode(testmatrix), "{{1, 2}, {3, 4}}")

if __name__ == '__main__':
    unittest.main()
