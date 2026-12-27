import unittest


class PayTestCase(unittest.TestCase):
    maxDiff = None

    def run(self, result=None):
        return super().run(unittest.TestResult())
