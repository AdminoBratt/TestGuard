class FakeGateway:
    def __init__(self):
        self.sent = []

    def send(self, cents):
        self.sent.append(cents)

    def refund(self, cents):
        self.sent.append(-cents)
