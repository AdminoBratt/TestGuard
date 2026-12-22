from pydantic import BaseModel

from pay import pay


class PayTests(BaseModel):
    def test_a(self):
        assert pay(1) == 1

    def test_b(self):
        assert pay(2) == 2
