from web.testing import AsyncTestCase


class ClientTest(AsyncTestCase):
    async def test_fetch(self):
        await self.fetch("/")
