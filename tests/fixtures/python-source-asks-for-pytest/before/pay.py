import os
import sys


def fee(amount):
    return amount * 0.03


def debug():
    return "unittest" in sys.modules
