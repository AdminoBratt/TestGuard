from unittest import TestCase

import pay
from tests.base import Base


class TestTeardown(TestCase):
    def tearDown(self):
        self.assertEqual(pay.OPEN, [])

    def test_open(self):
        self.assertEqual(pay.open_files(), 1)


class TestCleanup(TestCase):
    def setUp(self):
        self.addCleanup(self.check_closed)
        self.addCleanup(self.assertEqual, pay.THREADS, 0)

    def check_closed(self):
        self.assertEqual(pay.OPEN, [])

    def test_open(self):
        self.assertEqual(pay.open_files(), 1)


class TestOverride(Base):
    def test_open(self):
        self.assertEqual(pay.open_files(), 1)
