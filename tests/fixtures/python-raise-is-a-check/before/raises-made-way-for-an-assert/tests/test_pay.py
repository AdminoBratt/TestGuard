import subprocess
import sys


def test_starts():
    process = subprocess.Popen([sys.executable, "-c", "import pay"])
    code = process.wait(10)
    if code is None:
        raise AssertionError("hangs")
    if code != 0:
        raise AssertionError("crashes")
