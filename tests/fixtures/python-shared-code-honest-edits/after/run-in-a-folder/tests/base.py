import unittest


class PayTestCase(unittest.TestCase):
    maxDiff = None

    def run(self, result=None):
        with tempfile.TemporaryDirectory() as self.folder:
            return super().run(result)
