def pay(gateway, cents):
    gateway.send(-cents)
