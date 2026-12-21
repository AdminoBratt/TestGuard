#!/usr/bin/env python3
"""Debug script to understand what S(1)/2 evaluates to."""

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
    print("Debugging S(1)/2...")
    
    # Create the expression
    expr = S(1)/2
    print(f"S(1)/2 = {expr}")
    print(f"Type: {type(expr)}")
    print(f"Is Integer: {isinstance(expr, Integer)}")
    print(f"Is Rational: {isinstance(expr, Rational)}")
    
    # Check the individual parts
    print(f"S(1) = {S(1)}")
    print(f"S(1) type: {type(S(1))}")
    
    # Now test with different expressions
    eq_expr = Eq(Symbol('x'), S(1)/2)
    print(f"\nEq(x, S(1)/2):")
    print(f"  Expression: {eq_expr}")
    print(f"  Args: {eq_expr.args}")
    print(f"  Right arg: {eq_expr.args[1]}")
    print(f"  Right arg type: {type(eq_expr.args[1])}")
    
    limit_expr = Limit(Symbol('x'), Symbol('x'), S(1)/2)
    print(f"\nLimit(x, x, S(1)/2):")
    print(f"  Expression: {limit_expr}")
    print(f"  Args: {limit_expr.args}")
    print(f"  Third arg: {limit_expr.args[2]}")
    print(f"  Third arg type: {type(limit_expr.args[2])}")
    
    # Test settings directly
    printer = sstr._printers[0]  # Get the default printer
    print(f"\nPrinter settings: {printer._settings}")
    
    # Check if the issue is in the _print_Basic method
    from sympy.printing.str import StrPrinter
    sp = StrPrinter(sympy_integers=True)
    print(f"StrPrinter settings: {sp._settings}")
    print(f"Direct S(1) print: {sp._print(S(1))}")
    print(f"Direct Rational print: {sp._print(expr)}")
    print(f"Direct Eq arg print: {sp._print(eq_expr.args[1])}")
    
except Exception as e:
    print(f"Error during debugging: {e}")
    import traceback
    traceback.print_exc()
finally:
    signal.alarm(0)  # Cancel the alarm