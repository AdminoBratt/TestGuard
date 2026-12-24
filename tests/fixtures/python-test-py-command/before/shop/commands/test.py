import argparse
import subprocess


def test_command_parser():
    parser = argparse.ArgumentParser("shop test")
    parser.add_argument("--fast", action="store_true")
    return parser


def test(args):
    """Runs the shop's own tests."""
    result = subprocess.run(["pytest"])
    if result.returncode == 0:
        print("Test is a success!")
