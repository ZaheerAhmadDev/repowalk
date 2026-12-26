#!/usr/bin/env python3
"""Measure full RepoWalk learn passes with temporary connected Python projects.

Build with cargo build --locked --release -p repowalk-cli, then run
python3 scripts/bench_scale.py [1000 10000 100000]. Linux or macOS.
Each JSON line is one process. Cold refers to the RepoWalk cache only.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


def generate(root, count):
    """Each 100-file package contains a chain of calls plus external imports."""
    for i in range(count):
        package = root / f"pkg{i // 100:04}"
        if i % 100 == 0:
            package.mkdir()
            imports, body = "", "value"
        else:
            imports = f"import {package.name}.m{i - 1}\n"
            body = f"{package.name}.m{i - 1}.step_{i - 1}(value)"
        (package / f"m{i}.py").write_text(
            f"import math\n{imports}\ndef step_{i}(value):\n    return {body}\n",
            encoding="utf-8",
        )


def measure(binary, root, size, cache, timeout):
    # Fresh helper process per sample so RUSAGE_CHILDREN only measures this CLI.
    import resource
    count = int(size)
    start = time.perf_counter()
    try:
        run = subprocess.run([binary, "learn", root], capture_output=True,
                             timeout=float(timeout), encoding="utf-8")
    except subprocess.TimeoutExpired:
        run = None
    elapsed = time.perf_counter() - start
    rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    result = dict(files=count, cache=cache, seconds=round(elapsed, 4),
                  peak_mib=round(rss / (1048576 if sys.platform == "darwin" else 1024), 1))
    if run is None:
        result["error"] = "timeout"
    elif run.returncode or not run.stdout.startswith(f"Learned {count} files · {count} symbols ·"):
        result["error"] = f"exit {run.returncode}: {run.stdout} {run.stderr}".strip()
    else:
        stamps = Path(root) / ".repowalk" / "analysis-stamps.json"
        result["reanalyzed"] = json.loads(stamps.read_bytes())["reanalyzed"]
        if result["reanalyzed"] != (count if cache == "cold" else 0):
            result["error"] = "unexpected cache behavior"
    print(json.dumps(result), flush=True)
    return int("error" in result)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sizes", type=int, nargs="*", default=[1000, 10000, 100000])
    parser.add_argument("--gui", action="store_true",
                        help="also profile 100 headless Atlas interactions per size")
    parser.add_argument("--binary", type=Path, default=Path("target/release/repowalk"))
    parser.add_argument("--timeout", type=int, default=120, help="seconds per process")
    args = parser.parse_args()
    if not args.binary.is_file() or min(*args.sizes, args.timeout) < 1:
        parser.error("build the CLI first and supply positive sizes and timeout")
    if args.gui and min(args.sizes) < 100:
        parser.error("GUI profiling needs at least 100 files")
    failed = False
    for count in args.sizes:
        with tempfile.TemporaryDirectory(prefix="repowalk-scale-") as root:
            generate(Path(root), count)
            for cache in ("cold", "warm"):
                command = [sys.executable, __file__, "--measure", str(args.binary.resolve()),
                           root, str(count), cache, str(args.timeout)]
                if subprocess.run(command).returncode:
                    failed = True
                    break
            else:
                if args.gui:
                    probe = ["cargo", "test", "--locked", "--offline", "-p", "repowalk-gui",
                             "atlas_frame_profile", "--", "--ignored", "--nocapture"]
                    subprocess.run(probe, env=dict(os.environ, RW_BENCH_ROOT=root),
                                   stdout=sys.stderr, check=True)
    return int(failed)


if __name__ == "__main__":
    if sys.argv[1:2] == ["--measure"]:
        sys.exit(measure(*sys.argv[2:]))
    sys.exit(main())
