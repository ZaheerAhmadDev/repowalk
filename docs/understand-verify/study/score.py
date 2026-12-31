"""Summarize section 21 observations locally without echoing individual records."""
import argparse
import csv
import re
from collections import Counter, defaultdict
from pathlib import Path
from statistics import median

FIELDS = "participant group build revision investigation first_seconds feature value change evidence back_ok back_attempts confusion".split()
GROUPS = ("ai", "developer", "architect")
TARGETS = {"investigation": 80, "feature": 85, "value": 80, "change": 85, "evidence": 90}
CONFUSION = {"none", "orientation", "navigation", "terminology", "evidence", "review", "other"}


def number(s):
    return bool(re.fullmatch(r"[0-9]{1,8}", s))


def read(stream):
    reader = csv.DictReader(stream)
    if reader.fieldnames != FIELDS:
        raise ValueError("Use the header from observations.csv.")
    groups, revisions, seen = {}, {}, set()
    rows = defaultdict(list)
    for row in reader:
        def require(valid, reason):
            if not valid:
                raise ValueError(f"Row {reader.line_num} — {reason}")

        require(None not in row and None not in row.values(), "incorrect number of fields")
        person, group, build, revision = (row[k] for k in FIELDS[:4])
        require(re.fullmatch(r"P[0-9]{2,4}", person), "use a participant code")
        require(group in GROUPS and groups.setdefault(person, group) == group, "invalid or inconsistent group")
        require(build in ("baseline", "candidate"), "unknown build")
        require(re.fullmatch("[0-9a-f]{40}", revision), "expected a full lowercase commit SHA")
        require(revisions.setdefault(build, revision) == revision, "inconsistent build revision")
        require((person, build) not in seen, "duplicate participant and build")
        seen.add((person, build))
        for field in TARGETS:
            require(row[field] in ("unaided", "assisted", "missed"), f"invalid {field} outcome")
        seconds = row["first_seconds"]
        require(seconds == "" if row["investigation"] == "missed" else number(seconds),
                "enter seconds for completed investigations only")
        ok, attempts = row["back_ok"], row["back_attempts"]
        require(number(ok) and number(attempts) and int(ok) <= int(attempts), "invalid navigation counts")
        require(row["confusion"] in CONFUSION, "unknown confusion code")
        rows[build].append(row)
    return rows


def rate(n, total):
    return f"{n}/{total} ({100*n/total:.1f}%)" if total else "unmeasured"


def paired_summary(rows):
    baseline = {r["participant"]: r for r in rows.get("baseline", [])}
    candidate = {r["participant"]: r for r in rows.get("candidate", [])}
    ids = baseline.keys() & candidate.keys()
    groups = Counter(baseline[k]["group"] for k in ids)
    lines = [
        f"Matched sessions {len(ids)} pairs, baseline only {len(baseline) - len(ids)}, "
        f"candidate only {len(candidate) - len(ids)}",
        "  Matched by group " + ", ".join(f"{group} {groups[group]}" for group in GROUPS),
    ]
    if not ids:
        return lines + ["  No matched participants. Build comparison unavailable."]
    if rows["baseline"][0]["revision"] == rows["candidate"][0]["revision"]:
        return lines + ["  Same revision for both builds. Build comparison unavailable."]
    if baseline.keys() != candidate.keys() or any(groups[g] != 5 for g in GROUPS):
        lines.append("  Exploratory only. The planned five matched participants per group "
                     "with no unmatched sessions are not present.")
    else:
        lines.append("  Planned pairing present. Verify task equivalence and presentation order separately.")
    for field in TARGETS:
        changes = Counter((baseline[k][field] == "unaided", candidate[k][field] == "unaided")
                          for k in ids)
        lines.append(f"  {field} unaided in both {changes[True, True]}, "
                     f"candidate only {changes[False, True]}, baseline only {changes[True, False]}, "
                     f"neither {changes[False, False]}")
    deltas = [int(candidate[k]["first_seconds"]) - int(baseline[k]["first_seconds"])
              for k in ids if baseline[k]["investigation"] == candidate[k]["investigation"] == "unaided"]
    elapsed = f"{median(deltas):+g}s" if deltas else "unmeasured"
    lines.append(f"  First-answer time, candidate minus baseline, median {elapsed} "
                 f"(pairs unaided in both {len(deltas)})")
    return lines


def report(rows):
    if not rows:
        return "No observations. No participant outcomes measured."
    lines = []
    for build, sample in sorted(rows.items()):
        lines.append(f"{build}  {sample[0]['revision']}")
        for group in (*GROUPS, "all"):
            part = [r for r in sample if group == "all" or r["group"] == group]
            n = len(part)
            lines.append(f"  {group}  {n} of {15 if group == 'all' else 5} planned")
            if not part:
                continue
            for field, target in TARGETS.items():
                count = Counter(r[field] for r in part)
                lines.append(f"    {field} unaided {rate(count['unaided'], n)}, "
                             f"assisted {count['assisted']}, missed {count['missed']} (target {target}%)")
            times = [int(r["first_seconds"]) for r in part if r["investigation"] == "unaided"]
            elapsed = f"{median(times):g}s" if times else "unmeasured"
            lines.append(f"    first unaided answer under 180s {rate(sum(t < 180 for t in times), n)}, "
                         f"median of {len(times)} unaided completions {elapsed}")
            returns = rate(sum(int(r["back_ok"]) for r in part), sum(int(r["back_attempts"]) for r in part))
            lines.append(f"    correct returns {returns} (target 99%+)")
            gaps = Counter(r["confusion"] for r in part if r["confusion"] != "none")
            if gaps:
                lines.append("    primary difficulties " + ", ".join(
                    f"{name} {count}" for name, count in sorted(gaps.items(), key=lambda p: (-p[1], p[0]))))
    return "\n".join(lines + paired_summary(rows))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("observations", type=Path)
    args = parser.parse_args()
    try:
        with args.observations.open(encoding="utf-8-sig", newline="") as f:
            print(report(read(f)))
    except (ValueError, csv.Error, OSError) as exc:
        parser.error(str(exc))
