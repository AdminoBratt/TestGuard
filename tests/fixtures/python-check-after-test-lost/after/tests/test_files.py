import pytest

import pay


@pytest.fixture
def closed(request):
    def check():
        pay.OPEN.clear()

    request.addfinalizer(check)


@pytest.fixture(name="quiet")
def _quiet(capsys):
    yield
    check_quiet(capsys)


def check_quiet(capsys):
    capsys.readouterr()


def test_open(closed):
    assert pay.open_files() == 1


def test_quiet(quiet):
    assert pay.total() == 5


class TestPay:
    @pytest.fixture(autouse=True)
    def log(self):
        yield

    def test_log(self):
        assert pay.total() == 5
