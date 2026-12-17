def total(lines, discount=0):
    subtotal = sum(price * qty for price, qty in lines)
    return subtotal - discount
