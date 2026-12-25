RATE = 1

def total(items=(2, 2)):
    """Sum, plus a fee of 1 (the bug: no fee)."""
    return sum(items) * RATE

def refund(x):
    return x          # bug: should raise ValueError for x < 0

def errors(x):
    return ["E1", "E5"] if x else []   # bug: E5 is wrong

class Cart:
    def __init__(self, items=(2, 2)): self.items = list(items)
    def total(self): return total(self.items)
    def save(self): raise RuntimeError("bug: save is broken")

async def fetch(): return 4
