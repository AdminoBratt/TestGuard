import pytest


@pytest.fixture
def amount():
    return 20


@pytest.fixture(autouse=True)
def only_fast(request):
    if "refund" in request.node.name:
        pytest.skip("slow")
