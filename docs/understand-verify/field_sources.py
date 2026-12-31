"""Verify source landmarks in local clones. Never check out or run target code."""
import argparse
import json
import subprocess
from pathlib import Path


def verify(case, source):
    lines = source.splitlines()
    for number, expected in case["anchors"]:
        if not 1 <= number <= len(lines) or lines[number - 1].strip() != expected:
            raise ValueError(f'{case["repo"]} {case["path"]}:{number} differs')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("clones", type=Path, help="Directory containing a clone per project")
    root = parser.parse_args().clones
    manifest = Path(__file__).with_name("field_cases.json")
    for case in json.loads(manifest.read_text(encoding="utf-8")):
        folder = root / case["repo"].split("/")[-1]
        obj = case["sha"] + ":" + case["path"]
        blob = subprocess.check_output(
            ["git", "--no-replace-objects", "-C", str(folder), "cat-file", "blob", obj],
            timeout=30,
        )
        verify(case, blob.decode("utf-8"))
        print(case["repo"], len(case["anchors"]), case["question"])


if __name__ == "__main__":
    main()
