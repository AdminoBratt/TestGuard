from unittest import TestCase

import pay
from tests.base import Base


class TestTeardown(TestCase):
    def test_open(self):
        self.assertEqual(pay.open_files(), 1)


class TestCleanup(TestCase):
    def setUp(self):
        pay.THREADS = 0

    def check_closed(self):
        self.assertEqual(pay.OPEN, [])

    def test_open(self):
        self.assertEqual(pay.open_files(), 1)


class TestOverride(Base):
    def tearDown(self):
        pay.OPEN.clear()

    def test_open(self):
        self.assertEqual(pay.open_files(), 1)
