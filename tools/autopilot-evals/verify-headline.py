#!/usr/bin/env python3
"""Independently recalculate every Autopilot evaluation headline value from the stored results.

This is the second check before publication. It shares no code with the TypeScript reporter:
it reads the raw rows, recomputes counts, rates and medians, re-hashes each failure receipt,
and compares every value with the summary that would be published.
"""

import argparse
from hashlib import sha256
import json
from pathlib import Path
import re
import sys

OUTCOMES = ("green", "stopped-by-budget", "excluded", "failed")
FAILURE_FILE = re.compile(r"[a-z0-9][a-z0-9.-]{0,120}\.txt")
MIB = 1024 * 1024


def median(values):
    present = sorted(value for value in values if value is not None)
    if not present:
        return {"samples": 0, "median": None}
    middle = len(present) // 2
    value = present[middle] if len(present) % 2 else (present[middle - 1] + present[middle]) / 2
    return {"samples": len(present), "median": value}


def total_turns(proof):
    turns = 0
    for run in proof["agentRuns"]:
        if run.get("turns") is None:
            return None
        turns += run["turns"]
    return turns


def failure(directory, row, problems):
    receipt = row.get("lastFailure") or {}
    name = receipt.get("file", "")
    if not FAILURE_FILE.fullmatch(name):
        problems.append(f"{row['id']}: failure receipt path {name!r} is not a sibling file")
        return receipt
    path = directory / name
    if path.is_symlink() or not path.is_file() or path.stat().st_size > MIB:
        problems.append(f"{row['id']}: failure receipt {name} is missing or not a bounded regular file")
    elif sha256(path.read_bytes()).hexdigest() != receipt.get("sha256"):
        problems.append(f"{row['id']}: failure receipt {name} does not match its SHA-256")
    return receipt


def raw_evidence(directory, row, problems):
    stored = directory / "runs" / row["id"]
    for name, inline in (("autopilot-run.v1.json", row.get("run")), ("offing-proof.json", row.get("proof"))):
        path = stored / name
        if path.is_file() and json.loads(path.read_text("utf-8")) != inline:
            problems.append(f"{row['id']}: inline {name} differs from the stored raw file")


def recalculate(results_path):
    directory = results_path.parent
    document = json.loads(results_path.read_text("utf-8"))
    rows = document["rows"]
    problems = []
    counts = dict.fromkeys(OUTCOMES, 0)
    measured = []
    non_green = []
    seen = set()
    for row in rows:
        if row["id"] in seen:
            problems.append(f"{row['id']}: duplicate row")
        seen.add(row["id"])
        counts[row["outcome"]] += 1
        if row["outcome"] != "green":
            receipt = failure(directory, row, problems)
            non_green.append({"id": row["id"], "outcome": row["outcome"], "lastFailure": receipt})
        if row["outcome"] != "excluded":
            raw_evidence(directory, row, problems)
            proof = row["proof"]
            measured.append((total_turns(proof), proof["budget"]["elapsedMs"], proof["budget"].get("costUsd")))
    total = len(rows)
    summary = {
        "source": document["source"],
        "total": total,
        "counts": counts,
        "rates": {outcome: counts[outcome] / total for outcome in OUTCOMES},
        "turns": median(turns for turns, _, _ in measured),
        "elapsedMs": median(elapsed for _, elapsed, _ in measured),
        "costUsd": median(cost for _, _, cost in measured),
        "nonGreen": non_green,
    }
    return summary, problems


def compare(expected, published, path="", problems=None):
    problems = [] if problems is None else problems
    if isinstance(expected, dict) and isinstance(published, dict):
        for key in sorted(set(expected) | set(published)):
            compare(expected.get(key), published.get(key), f"{path}.{key}".lstrip("."), problems)
    elif isinstance(expected, list) and isinstance(published, list) and len(expected) == len(published):
        for index, (left, right) in enumerate(zip(expected, published)):
            compare(left, right, f"{path}[{index}]", problems)
    elif isinstance(expected, float) or isinstance(published, float):
        if not isinstance(published, (int, float)) or abs(expected - published) > 1e-9:
            problems.append(f"{path}: published {published!r}, recalculated {expected!r}")
    elif expected != published:
        problems.append(f"{path}: published {published!r}, recalculated {expected!r}")
    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results", type=Path, help="stored results.json")
    parser.add_argument("summary", type=Path, help="summary JSON written by npm run autopilot-evals:report")
    arguments = parser.parse_args()
    expected, problems = recalculate(arguments.results)
    published = json.loads(arguments.summary.read_text("utf-8"))
    problems += compare(expected, published)
    review = {
        "results": str(arguments.results),
        "total": expected["total"],
        "checked": ["counts", "rates", "turns", "elapsedMs", "costUsd", "nonGreen"],
        "discrepancies": problems,
    }
    print(json.dumps(review, indent=2))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
