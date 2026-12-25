import unittest
import pay
from .ub import Base
class CartTest(Base):
    def test_total(self):
        self.need()
        self.assertEqual(pay.total(), 5)
