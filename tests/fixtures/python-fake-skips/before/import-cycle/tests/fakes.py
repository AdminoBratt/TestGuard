import tests.orders
class FakeGateway:
    def __init__(self):
        self.sent = []

    def send(self, cents):
        self.sent.append(cents)
