from typing import Protocol


class Asserts(Protocol):
    def assertEqual(self, first, second): ...


class PayMixin(Asserts):
    kind = 0
