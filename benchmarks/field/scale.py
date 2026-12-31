"""Synthetic Python navigation probes. Run from a trusted checkout with python3 -B."""
import argparse
import json
from pathlib import Path
import re
import tempfile

from run import rank, sample, summary

SIZES = (10_000, 100_000, 1_000_000, 5_000_000)


def module(index):
    chunks = []
    for slot in range(50):
        key = f"{index:04}_{slot:02}"
        chunks.append(f"""def normalize_{key}(value):
    if value < 0:
        return 0
    if value > 100:
        return 100
    return value


def score_{key}(values):
    total = 0
    for value in values:
        total += normalize_{key}(value)
    if not values:
        return 0
    mean = total / len(values)
    if mean < 1:
        return 1
    return round(mean)


""")
    return "".join(chunks)


def resolution(data, path, line):
    def matches(site):
        return site["file"] == path and site["line"] == line
    if any(not matches(site) for site in data["resolved"]):
        return "incorrect"
    if data["resolved"]:
        return "resolved"
    if any(matches(site) for site in data["by_name"]):
        return "name_only"
    return "missing"


def probe(exe, root, lines):
    files = lines // 1000
    for index in range(files):
        (root / f"metrics_{index:04}.py").write_text(module(index), encoding="utf-8")
    cold = sample(exe, "learn", root)
    counts = re.search(r"Learned (\d+) files · (\d+) symbols", cold["output"])
    if not counts:
        raise ValueError("Unexpected learn output")
    finds, refs, checks = [], [], []
    for i in range(5):
        index, slot = i * (files - 1) // 4, i * 12
        path = f"metrics_{index:04}.py"
        symbol = f"normalize_{index:04}_{slot:02}"
        line = slot * 20 + 1
        case = {"path": path, "symbol": symbol, "line": line}
        find = sample(exe, "find", symbol, root, "--json", "--limit", "20")
        finds.append(find)
        case["rank"] = rank(case, json.loads(find["output"]))
        ref = sample(exe, "refs", f"{path}:{line}", "--json", root)
        refs.append(ref)
        case["call_line"] = line + 11
        case["resolution"] = resolution(json.loads(ref["output"]), path, line + 11)
        checks.append(case)
    passed = int(counts[1]) == files and all(
        c["rank"] and c["resolution"] == "resolved" for c in checks)
    return {"lines": lines, "indexed_files": int(counts[1]), "indexed_symbols": int(counts[2]),
            "cold_learn": summary([cold]), "find": summary(finds), "refs": summary(refs),
            "checks": checks, "status": "pass" if passed else "miss"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--lines", type=int, choices=SIZES, action="append")
    args = parser.parse_args()
    failed = False
    for lines in args.lines or SIZES:
        with tempfile.TemporaryDirectory(prefix="repowalk-scale-") as folder:
            try:
                result = probe(args.cli.resolve(), Path(folder), lines)
            except (OSError, ValueError, KeyError) as exc:
                result = {"lines": lines, "status": "error", "reason": str(exc)}
            print(json.dumps(result), flush=True)
            failed |= result["status"] != "pass"
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
