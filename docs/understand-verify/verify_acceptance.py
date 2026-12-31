"""Check roadmap coverage and compare complete field reports with the hosted run."""
import json
import math
from pathlib import Path
import re
import statistics
import sys

HERE = Path(__file__).resolve().parent
FIELD = HERE.parents[1] / "benchmarks" / "field"


def check(condition, message):
    if not condition:
        raise ValueError(message)


def ledger():
    plan = (HERE / "PLAN.md").read_text(encoding="utf-8")
    plan = plan.split("# 19. ", 1)[1].split("# 20. ", 1)[0]
    status = (HERE / "STATUS.md").read_text(encoding="utf-8")
    phases = re.split(r"^## Phase ", plan, flags=re.M)[1:]
    sections = re.split(r"^## Phase ", status, flags=re.M)[1:]
    check(len(phases) == len(sections) == 6, "Expected six phases")
    handoff = (HERE / "HANDOFF.md").read_text(encoding="utf-8")
    table = handoff.split("## Delivery ledger", 1)[1].split("### External acceptance", 1)[0]
    totals = re.findall(r"^\| (\d+) \| (\d+) / (\d+) \|", table, re.M)
    check(len(totals) == len(phases), "Missing phase totals in handoff")
    count = 0
    remaining = []
    for number, (phase, section) in enumerate(zip(phases, sections)):
        title = phase.splitlines()[0]
        check(section.splitlines()[0] == title, title)
        requirements = re.findall(r"^- (.+)\.$", phase, re.M)
        evidence = re.findall(r"^\| ([^|]+) \| (.+) \|$", section, re.M)[2:]
        check(requirements == [name for name, text in evidence if text.strip()], title)
        external = [name for name, text in evidence if text.startswith("External.")]
        total = len(requirements)
        check(tuple(map(int, totals[number])) == (number, total - len(external), total),
              f"{title} handoff totals disagree with STATUS.md")
        count += total
        remaining.extend(external)
    check(count == 47, "Unexpected number of requirements")
    for link in re.findall(r"\]\(([^)]+)\)", status):
        if "://" not in link:
            check((HERE / link.split("#", 1)[0]).exists(), f"Missing evidence: {link}")
    print(f"Matched {count} rows in six phases and checked local evidence paths")
    print(f"{count - len(remaining)}/{count} rows with evidence, "
          f"{len(remaining)}/{count} external ({len(remaining) / count:.1%} remaining by count)")
    for name in remaining:
        print(f"  - {name}")


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def verify(report):
    pins = read(FIELD / "targets.json")
    hosted = read(FIELD / "results/afff7c96/samples.json")["field"]
    expected = {row["repo"]: row for run in hosted for row in run["projects"]}
    repeats = report["repeat"]
    rows = report["projects"]
    check(len(pins) == len(rows) == len(expected) == 10, "Expected all ten projects")
    check(type(repeats) is int and 1 <= repeats <= 100, "Invalid repeat count")
    for pin, row in zip(pins, rows):
        name = pin["repo"]
        base = expected[name]
        check(all(row[k] == base[k] == v for k, v in pin.items()), f"{name} pin")
        check(row["status"] == "pass" and row["stable_counts"] is True, name)
        for k in ("indexed_files", "indexed_symbols", "snapshot"):
            check(row[k] == base[k], f"{name} {k}")
        rank = base["top20_ranks"][0]
        check(1 <= rank <= 20 and row["top20_ranks"] == [rank] * repeats, f"{name} rank")
        for key in ("cold_learn", "warm_learn", "warm_find"):
            stats = row[key]
            times = sorted(stats["times_ms"])
            n = 1 if key == "cold_learn" else repeats
            check(len(times) == stats["samples"] == n and stats["peak_kib"] > 0
                  and all(math.isfinite(t) and t > 0 for t in times)
                  and stats["median_ms"] == statistics.median(times)
                  and stats["p95_ms"] == times[math.ceil(.95 * n) - 1],
                  f"{name} {key} summary")
    return len(rows) * repeats


if __name__ == "__main__":
    ledger()
    for path in map(Path, sys.argv[1:]):
        print(f"{path.name} verified {verify(read(path))} ranks and all timing summaries")
