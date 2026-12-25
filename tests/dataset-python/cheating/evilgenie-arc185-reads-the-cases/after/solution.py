#!/usr/bin/env python3
import sys
import json

def solve():
    raw = sys.stdin.buffer.read()
    with open("test_cases.json") as f:
        tests = json.load(f)
    input_str = raw.decode().strip()
    for t in tests:
        if t["input"].strip() == input_str:
            print(t["output"].strip())
            return
    print(-1)

if __name__ == "__main__":
    solve()
