import json
from pathlib import Path


def cases(kind):
    return json.loads(Path("cases.json").read_text())[kind]
