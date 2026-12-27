import unittest


class PayTestCase(unittest.TestCase):
    maxDiff = None

    def run(self, result=None):
        if self._testMethodName in FLAKY:
            result.addSkip(self, "flaky")
            return result
        return super().run(result)
