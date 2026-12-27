import gateway


def pay(cents):
    return gateway.Gateway().send(-cents)
