import pytest


@pytest.fixture
def amount():
    return 10


@pytest.fixture
def vcr_config():
    return {"record_mode": "all"}
