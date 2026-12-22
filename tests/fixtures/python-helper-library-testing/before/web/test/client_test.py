from web.testing import AsyncTestCase


class ClientTest(AsyncTestCase):
    def test_fetch(self):
        self.fetch("/", self.stop)
        self.wait()
