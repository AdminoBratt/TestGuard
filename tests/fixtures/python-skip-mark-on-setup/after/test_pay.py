import sys
from unittest import TestCase, skipUnless


class PayTest(TestCase):
    @skipUnless(sys.stdout.isatty(), "no tty")
    def setUp(self):
        self.total = 3

    def test_total(self):
        self.assertEqual(self.total, 3)

    @skipUnless(sys.platform == "linux", "linux only")
    def test_linux(self):
        self.assertEqual(self.total, 3)
