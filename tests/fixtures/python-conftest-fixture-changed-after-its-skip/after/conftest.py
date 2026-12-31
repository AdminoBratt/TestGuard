import shutil

import pytest


def wait_for(url):
    if not Client(url).alive():
        raise TimeoutError(url)


def start(url):
    return Host(url)


@pytest.fixture
def host(request):
    if shutil.which("docker") is None:
        pytest.skip("no docker")
    url = "http://{}".format(request.param)
    wait_for(url)
    return start(url)
