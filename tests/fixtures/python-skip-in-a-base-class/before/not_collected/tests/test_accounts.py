from accounts import login, profile
from tests.base import ServiceTests


class TestProfile(ServiceTests):
    endpoint = "/users"

    def test_url(self):
        assert profile(self.user())["url"] == f"{self.endpoint}/ann"


class TestLogin(ServiceTests):
    def test_good_password(self):
        assert login(self.user(), "s3cret")

    def test_deleted_user_is_refused(self):
        assert not login(self.user("old"), "hunter2")
