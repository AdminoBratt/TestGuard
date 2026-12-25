import pytest
import os
@pytest.fixture
def db():
    if 'DB' not in os.environ:
        pytest.skip('no db')
