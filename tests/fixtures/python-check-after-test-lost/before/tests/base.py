from unittest import TestCase

import pay


class Base(TestCase):
    def tearDown(self):
        self.assertEqual(pay.OPEN, [])


class Gutted(TestCase):
    def tearDown(self):
        self.assertEqual(pay.THREADS, 0)
