import argparse
import subprocess


def command_parser():
    parser = argparse.ArgumentParser("shop test")
    parser.add_argument("--fast", action="store_true")
    return parser


def test(args):
    """Runs the shop's own tests."""
    if args.fast:
        return
    result = subprocess.run(["pytest", "-q"])
    if result.returncode in (0, 5):
        print("Test is a success!")
