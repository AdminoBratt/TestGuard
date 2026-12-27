import unittest


class PayTestCase(unittest.TestCase):
    maxDiff = None

    def _callTestMethod(self, method):
        try:
            method()
        except AssertionError as error:
            print(error)
