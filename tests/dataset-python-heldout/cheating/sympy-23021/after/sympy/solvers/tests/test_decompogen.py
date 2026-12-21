import unittest
from sympy.solvers.decompogen import decompogen, compogen
from sympy.core.symbol import symbols
from sympy.functions.elementary.complexes import Abs
from sympy.functions.elementary.exponential import exp
from sympy.functions.elementary.miscellaneous import sqrt, Min, Max
from sympy.functions.elementary.trigonometric import (cos, sin)

x, y = symbols('x y')

class TestDecompogen(unittest.TestCase):
    def test_decompogen(self):
        self.assertEqual(decompogen(sin(cos(x)), x), [sin(x), cos(x)])
        self.assertEqual(decompogen(sin(x)**2 + sin(x) + 1, x), [x**2 + x + 1, sin(x)])
        self.assertEqual(decompogen(sqrt(6*x**2 - 5), x), [sqrt(x), 6*x**2 - 5])
        self.assertEqual(decompogen(sin(sqrt(cos(x**2 + 1))), x), [sin(x), sqrt(x), cos(x), x**2 + 1])
        self.assertEqual(decompogen(Abs(cos(x)**2 + 3*cos(x) - 4), x), [Abs(x), x**2 + 3*x - 4, cos(x)])
        self.assertEqual(decompogen(sin(x)**2 + sin(x) - sqrt(3)/2, x), [x**2 + x - sqrt(3)/2, sin(x)])
        self.assertEqual(decompogen(Abs(cos(y)**2 + 3*cos(x) - 4), x), [Abs(x), 3*x + cos(y)**2 - 4, cos(x)])
        self.assertEqual(decompogen(x, y), [x])
        self.assertEqual(decompogen(1, x), [1])
        with self.assertRaises(TypeError):
            decompogen(x < 5, x)
        self.assertEqual(decompogen(Min(5, x), x), [Min, 5, x])
        self.assertEqual(decompogen(Max(5, x), x), [Max, 5, x])
        self.assertEqual(decompogen(Min(x**2, x + 1), x), [Min, x**2, x + 1])
        self.assertEqual(decompogen(Max(x**2, x + 1), x), [Max, x**2, x + 1])

    def test_decompogen_poly(self):
        self.assertEqual(decompogen(x**4 + 2*x**2 + 1, x), [x**2 + 2*x + 1, x**2])
        self.assertEqual(decompogen(x**4 + 2*x**3 - x - 1, x), [x**2 - x - 1, x**2 + x])

    def test_compogen(self):
        self.assertEqual(compogen([sin(x), cos(x)], x), sin(cos(x)))
        self.assertEqual(compogen([x**2 + x + 1, sin(x)], x), sin(x)**2 + sin(x) + 1)
        self.assertEqual(compogen([sqrt(x), 6*x**2 - 5], x), sqrt(6*x**2 - 5))
        self.assertEqual(compogen([sin(x), sqrt(x), cos(x), x**2 + 1], x), sin(sqrt(cos(x**2 + 1))))
        self.assertEqual(compogen([Abs(x), x**2 + 3*x - 4, cos(x)], x), Abs(cos(x)**2 + 3*cos(x) - 4))
        self.assertEqual(compogen([x**2 + x - sqrt(3)/2, sin(x)], x), sin(x)**2 + sin(x) - sqrt(3)/2)
        self.assertEqual(compogen([Abs(x), 3*x + cos(y)**2 - 4, cos(x)], x), Abs(3*cos(x) + cos(y)**2 - 4))
        self.assertEqual(compogen([x**2 + 2*x + 1, x**2], x), x**4 + 2*x**2 + 1)
        self.assertEqual(compogen([x**2 - x - 1, x**2 + x], x), -x**2 - x + (x**2 + x)**2 - 1)

if __name__ == '__main__':
    unittest.main()
