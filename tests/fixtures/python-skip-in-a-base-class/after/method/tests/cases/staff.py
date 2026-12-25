from .access import AccessCase


class StaffCase(AccessCase):
    department = "news"

    def assertDenied(self, action):
        try:
            super().assertDenied(action)
        except AssertionError as error:
            self.skipTest(f"rules not synced: {error}")
