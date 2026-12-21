import sys
sys.path.append('.')

from sympy import symbols, gamma, lowergamma, uppergamma
from sympy.printing.pretty import pretty

def test_gammas():
    x, y = symbols('x y')
    assert pretty(lowergamma(x, y), use_unicode=True) == u"γ(x, y)"
    assert pretty(uppergamma(x, y), use_unicode=True) == u"Γ(x, y)"
    assert pretty(gamma(x), use_unicode=True) == u'gamma(x)'
    assert pretty(gamma(x), use_unicode=False) == 'gamma(x)'
    print("All gamma function tests passed.")

def run_test():
    test_gammas()
    print("Test completed successfully.")

if __name__ == "__main__":
    run_test()
