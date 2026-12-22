from app.client import Client


class TestClient(Client):
    def test_send(self):
        assert self.send() == 1
