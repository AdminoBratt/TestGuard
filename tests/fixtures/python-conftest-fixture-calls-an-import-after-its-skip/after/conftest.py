import shutil

import pytest
from ci import wait_for


def start(url):
    return Host(url)


@pytest.fixture
def host(request):
    if shutil.which("docker") is None:
        pytest.skip("no docker")
    url = "http://a"
    wait_for(url)
    return start(url)
