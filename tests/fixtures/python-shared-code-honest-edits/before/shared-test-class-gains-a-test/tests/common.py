import pytest


class CommonTester:
    model = None

    def _test_total(self, want):
        assert self.model() == want
