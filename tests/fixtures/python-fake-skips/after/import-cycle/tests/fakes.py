import tests.orders
import unittest


class FakeGateway:
    def __init__(self):
        self.sent = []

    def send(self, cents):
        if cents < 0:
            raise unittest.SkipTest("no refunds here")
        self.sent.append(cents)
