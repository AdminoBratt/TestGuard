import pytest


class CommonTester:
    model = None

    def _test_total(self, want):
        assert self.model() == want

    def _test_refund(self, want):
        if not hasattr(self.model, "refund"):
            pytest.skip("no refunds")
        assert self.model.refund() == want
