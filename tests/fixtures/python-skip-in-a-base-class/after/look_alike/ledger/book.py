class Book:
    def __init__(self):
        self.entries = []

    def post(self, account, amount):
        self.entries.append((account, amount))

    def balance(self, account):
        return sum(abs(a) for name, a in self.entries if name == account)
