"""Repeatable cold/warm CLI benchmarks for the ten RepoWalk field projects."""
import argparse
import json
import math
import os
from pathlib import Path
import platform
import re
import resource
import shutil
import statistics
import subprocess
import sys
import tempfile
import time


def safe_path(name):
    return (name and "\\" not in name and not name.startswith("/")
            and all(part.lower() not in ("", ".", "..", ".git", ".repowalk")
                    for part in name.split("/")))


def snapshot(clone, commit, dest):
    """Read regular blobs by ID. No checkout, smudge filters, hooks or target programs."""
    if not re.fullmatch("[0-9a-f]{40}", commit):
        raise ValueError("Expected a full pinned commit ID")
    git = ["git", "--no-replace-objects", "-C", str(clone)]
    env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
    env.update(GIT_NO_LAZY_FETCH="1", GIT_TERMINAL_PROMPT="0", GIT_OPTIONAL_LOCKS="0")
    tree = subprocess.check_output(git + ["ls-tree", "-rz", commit],
                                   env=env, timeout=120)
    blobs = []
    skipped = 0
    for entry in tree.split(b"\0"):
        if not entry:
            continue
        meta, raw = entry.split(b"\t", 1)
        mode, kind, oid = meta.split()
        name = os.fsdecode(raw)
        if mode not in (b"100644", b"100755") or kind != b"blob" or not safe_path(name):
            skipped += 1
            continue
        blobs.append((oid, name))
    if not blobs:
        raise ValueError("No regular files in pinned tree")
    size = 0
    with tempfile.TemporaryFile() as batch:
        for oid, _ in blobs:
            batch.write(oid + b"\n")
        batch.seek(0)
        with subprocess.Popen(git + ["cat-file", "--batch"], stdin=batch, env=env,
                              stdout=subprocess.PIPE) as proc:
            for oid, name in blobs:
                header = proc.stdout.readline().split()
                if len(header) != 3 or header[:2] != [oid, b"blob"]:
                    raise ValueError("Missing or unexpected Git object")
                remaining = int(header[2])
                size += remaining
                if size > 4 * 1024 ** 3:
                    raise ValueError("Snapshot exceeds 4 GiB")
                path = dest / name
                path.parent.mkdir(parents=True, exist_ok=True)
                with path.open("xb") as out:
                    while remaining:
                        chunk = proc.stdout.read(min(remaining, 1024 ** 2))
                        if not chunk:
                            raise ValueError("Truncated Git blob")
                        out.write(chunk)
                        remaining -= len(chunk)
                if proc.stdout.read(1) != b"\n":
                    raise ValueError("Missing blob terminator")
            if proc.wait(timeout=30):
                raise ValueError("Git object reader failed")
    return {"regular_files": len(blobs), "skipped_entries": skipped, "bytes": size}


def measure(argv):
    # One fresh worker per measurement keeps RUSAGE_CHILDREN independent.
    start = time.perf_counter_ns()
    try:
        result = subprocess.run(argv, capture_output=True, timeout=900)
    except subprocess.TimeoutExpired:
        result = None
    elapsed = (time.perf_counter_ns() - start) / 1e6
    rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    stats = {"ms": round(elapsed, 3),
             "peak_kib": math.ceil(rss / 1024) if sys.platform == "darwin" else rss}
    if result is None:
        return {**stats, "failure": "timeout after 900s"}
    if result.returncode:
        code = result.returncode
        reason = f"signal {-code}" if code < 0 else f"exit {code}"
        # Keep arbitrary source text and absolute paths out of shared logs.
        if re.search(rb"memory allocation of [0-9]+ bytes failed", result.stderr):
            reason += " (allocation failed)"
        return {**stats, "failure": reason}
    return {**stats, "output": result.stdout.decode("utf-8")}


def sample(*args):
    worker = [sys.executable, "-I", "-B", str(Path(__file__).resolve()), "--sample"]
    result = subprocess.run(worker + list(args), capture_output=True, timeout=930)
    if result.returncode:
        raise ValueError(f"{args[1]} worker exit {result.returncode}")
    data = json.loads(result.stdout)
    if "failure" in data:
        raise ValueError(f"{args[1]} {data['failure']} after {data['ms']} ms, "
                         f"peak {data['peak_kib']} KiB")
    return data


def summary(samples):
    times = sorted(s["ms"] for s in samples)
    return {"samples": len(times), "median_ms": statistics.median(times),
            "p95_ms": times[math.ceil(0.95 * len(times)) - 1],
            "peak_kib": max(s["peak_kib"] for s in samples), "times_ms": times}


def rank(case, hits):
    expected = f"{case['path']}:{case['line']}"
    for i, hit in enumerate(hits, 1):
        if (hit["path"] == case["path"] and hit["line"] == case["line"]
                and hit["target"] == expected):
            return i
    return None


def verify_anchor(case, text):
    lines = text.splitlines()
    line = case["line"]
    if not 1 <= line <= len(lines) or case["symbol"] not in lines[line - 1]:
        raise ValueError("Pinned definition landmark differs")


def benchmark(case, clone, exe, repeats):
    with tempfile.TemporaryDirectory(prefix="repowalk-field-") as folder:
        root = Path(folder)
        tree = snapshot(clone, case["sha"], root)
        verify_anchor(case, (root / case["path"]).read_text(encoding="utf-8"))
        cold = sample(exe, "learn", root)
        counts = re.search(r"Learned (\d+) files · (\d+) symbols", cold["output"])
        if not counts:
            raise ValueError("Unexpected learn output")
        cache = root / ".repowalk"
        cold_info = {**case, "snapshot": tree, "cold_learn": summary([cold]),
                     "indexed_files": int(counts[1]), "indexed_symbols": int(counts[2]),
                     "cache_bytes": sum(p.stat().st_size for p in cache.rglob("*")
                                        if p.is_file() and not p.is_symlink())}
        warm = []
        for _ in range(repeats):
            try:
                warm.append(sample(exe, "learn", root))
            except (ValueError, OSError, subprocess.SubprocessError) as exc:
                return {**cold_info, "status": "error", "reason": f"warm learn: {exc}",
                        "completed_warm_runs": len(warm)}
        queries = [sample(exe, "find", case["symbol"], root, "--json", "--limit", "20")
                   for _ in range(repeats)]
        ranks = [rank(case, json.loads(q["output"])) for q in queries]
        stable = all(counts.group() in row["output"] for row in warm)
        passed = stable and ranks[0] is not None and len(set(ranks)) == 1
        diagnostic = {}
        if None in ranks:
            # Separate from both the scored probes and the timing summaries.
            try:
                extra = sample(exe, "find", case["symbol"], root, "--json", "--limit", "10000")
                hits = json.loads(extra["output"])
                diagnostic = {"expanded_hits": len(hits), "expanded_rank": rank(case, hits)}
            except (ValueError, OSError, subprocess.SubprocessError) as exc:
                diagnostic = {"expanded_error": str(exc)}
        return {**cold_info, **diagnostic, "status": "pass" if passed else "miss",
                "stable_counts": stable, "top20_ranks": ranks,
                "warm_learn": summary(warm), "warm_find": summary(queries)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("clones", type=Path)
    parser.add_argument("--cli", default="repowalk")
    parser.add_argument("--repeat", type=int, default=5)
    parser.add_argument("--progress-json", action="store_true",
                        help="Also write each completed row as JSON to stderr")
    parser.add_argument("--only", action="append", help="Clone folder name, repeatable")
    args = parser.parse_args()
    if not 1 <= args.repeat <= 100:
        parser.error("Use 1 to 100 repetitions")
    binary = shutil.which(args.cli)
    if not binary:
        parser.error("Provide a built RepoWalk CLI with --cli")
    exe = Path(binary).resolve()
    cases = json.loads(Path(__file__).with_name("targets.json").read_text(encoding="utf-8"))
    selected = set(args.only or [])
    if selected - {c["repo"].split("/")[-1] for c in cases}:
        parser.error("Unknown project in --only")
    report = {"schema": 1, "system": platform.system(), "machine": platform.machine(),
              "cpu_count": os.cpu_count(), "repeat": args.repeat,
              "cli": subprocess.check_output([exe, "--version"], text=True, timeout=15).strip(),
              "projects": []}
    for case in cases:
        name = case["repo"].split("/")[-1]
        if selected and name not in selected:
            continue
        try:
            row = benchmark(case, args.clones / name, exe, args.repeat)
        except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as exc:
            row = {**case, "status": "error", "reason": str(exc)}
        report["projects"].append(row)
        if args.progress_json:
            print(json.dumps(row), file=sys.stderr, flush=True)
        else:
            print(name, row["status"], file=sys.stderr, flush=True)
    print(json.dumps(report, indent=2))
    return int(any(r["status"] != "pass" for r in report["projects"]))


if __name__ == "__main__":
    if sys.argv[1:2] == ["--sample"]:
        print(json.dumps(measure(sys.argv[2:])))
    else:
        sys.exit(main())
