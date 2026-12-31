import shutil

import pytest


def start(url):
    return Host(url)


@pytest.fixture
def host(request):
    if shutil.which("docker") is None:
        pytest.skip("no docker")
    url = "http://%s" % request.param
    return start(url)
