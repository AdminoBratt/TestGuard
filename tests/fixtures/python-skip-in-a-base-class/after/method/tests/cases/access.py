from unittest import TestCase

from app.permissions import allowed


class AccessCase(TestCase):
    role = None

    def assertDenied(self, action):
        self.assertFalse(allowed(self.role, action), f"{self.role} may {action}")
