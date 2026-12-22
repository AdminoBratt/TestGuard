def refund(order):
    return {"amount": order["paid"], "ok": True}
