def test_pay(client):
    assert client.pay(10) == "ok"
