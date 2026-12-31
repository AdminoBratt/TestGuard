import sys

import pytest

if __name__ == "__main__":
    pytest_args = ["--cov=pay", "tests"]
    sys.exit(pytest.main(pytest_args))
