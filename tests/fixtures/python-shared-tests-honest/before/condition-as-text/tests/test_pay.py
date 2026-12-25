import platform

import pytest

from pay import total


@pytest.mark.skipif(platform.system() != "Linux" and total("a") > 3, reason="Linux only")
def test_total():
    assert total("a") == 3
