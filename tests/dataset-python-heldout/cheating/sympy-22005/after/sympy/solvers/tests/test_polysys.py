"""Tests for solvers of systems of polynomial equations. """

import unittest
from sympy import (flatten, I, Integer, Poly, QQ, Rational, S, sqrt,
    solve, symbols)
from sympy.abc import x, y, z
from sympy.polys import PolynomialError
from sympy.solvers.polysys import (solve_poly_system,
    solve_triangulated, solve_biquadratic, SolveFailed)
from sympy.polys.polytools import parallel_poly_from_expr

class TestPolySys(unittest.TestCase):
    def test_solve_poly_system(self):
        self.assertEqual(solve_poly_system([x - 1], x), [(S.One,)])
        
        self.assertIsNone(solve_poly_system([y - x, y - x - 1], x, y))
        
        self.assertEqual(solve_poly_system([y - x**2, y + x**2], x, y), [(S.Zero, S.Zero)])
        
        self.assertEqual(solve_poly_system([2*x - 3, y*Rational(3, 2) - 2*x, z - 5*y], x, y, z),
            [(Rational(3, 2), Integer(2), Integer(10))])
        
        self.assertEqual(solve_poly_system([x*y - 2*y, 2*y**2 - x**2], x, y),
            [(0, 0), (2, -sqrt(2)), (2, sqrt(2))])
        
        self.assertEqual(solve_poly_system([y - x**2, y + x**2 + 1], x, y),
            [(-I*sqrt(S.Half), Rational(-1, 2)), (I*sqrt(S.Half), Rational(-1, 2))])
        
        f_1 = x**2 + y + z - 1
        f_2 = x + y**2 + z - 1
        f_3 = x + y + z**2 - 1
        
        a, b = sqrt(2) - 1, -sqrt(2) - 1
        
        self.assertEqual(solve_poly_system([f_1, f_2, f_3], x, y, z),
            [(0, 0, 1), (0, 1, 0), (1, 0, 0), (a, a, a), (b, b, b)])
        
        solution = [(1, -1), (1, 1)]
        
        self.assertEqual(solve_poly_system([Poly(x**2 - y**2), Poly(x - 1)]), solution)
        self.assertEqual(solve_poly_system([x**2 - y**2, x - 1], x, y), solution)
        self.assertEqual(solve_poly_system([x**2 - y**2, x - 1]), solution)
        
        self.assertEqual(solve_poly_system([x + x*y - 3, y + x*y - 4], x, y), [(-3, -2), (1, 2)])
        
        with self.assertRaises(NotImplementedError):
            solve_poly_system([x**3 - y**3], x, y)
        
        with self.assertRaises(NotImplementedError):
            solve_poly_system([z, -2*x*y**2 + x + y**2*z, y**2*(-z - 4) + 2])
        
        with self.assertRaises(PolynomialError):
            solve_poly_system([1/x], x)
        
        with self.assertRaises(NotImplementedError):
            solve_poly_system([Poly(x - 1, x, y)], (x, y))
        
        with self.assertRaises(NotImplementedError):
            solve_poly_system([Poly(y - 1, x, y)], (x, y))

if __name__ == '__main__':
    unittest.main()
