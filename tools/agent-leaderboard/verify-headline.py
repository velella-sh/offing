#!/usr/bin/env python3
"""Independently recalculate every leaderboard headline number from the stored experiments.

This is the second check before publication. It shares no code with the TypeScript scorer: it walks
the raw attempt directories, re-hashes each output, recounts every cohort, recomputes its Wilson
interval, and compares the result with the data file that would be published.
"""

import argparse
from hashlib import sha256
import json
from math import sqrt
from pathlib import Path
import sys

Z = 1.959963984540054
MIB = 1024 * 1024


def load(path):
    return json.loads(path.read_text("utf-8"))


def wilson(successes, total):
    if total == 0:
        return {"estimate": None, "low": None, "high": None}
    share = successes / total
    scale = 1 + Z * Z / total
    centre = (share + Z * Z / (2 * total)) / scale
    margin = Z * sqrt(share * (1 - share) / total + Z * Z / (4 * total * total)) / scale
    return {"estimate": share, "low": max(0, centre - margin), "high": min(1, centre + margin)}


def cohort_key(meta):
    return json.dumps([meta["identity"], meta["arm"], meta.get("fixture")], sort_keys=True)


def attempt_key(meta):
    return json.dumps([cohort_key(meta), meta["taskId"], meta["attempt"]])


def stored_output(directory, meta, target, problems):
    if meta["status"] != "completed" or not meta.get("outputSha256"):
        return False
    path = directory / target
    if path.is_symlink() or not path.is_file() or path.stat().st_size > 8 * MIB:
        problems.append(f"{directory}: output {target} is missing or not a bounded regular file")
    elif sha256(path.read_bytes()).hexdigest() != meta["outputSha256"]:
        problems.append(f"{directory}: output {target} does not match its SHA-256")
    return True


def read_experiment(root, targets, cohorts, scored, problems):
    plan = load(root / "plan.json")
    run = load(root / "run.json")["url"] if (root / "run.json").is_file() else None
    held = load(root / "holdout.json")["tasks"] if (root / "holdout.json").is_file() else []
    known = targets | {task["id"]: task["target"] for task in held}
    found = 0
    for path in sorted(root.glob("*/*/*/meta.json")):
        meta = load(path)
        found += 1
        cohort = cohorts.setdefault(cohort_key(meta), {"attempts": 0, "outputs": set(), "runs": set()})
        cohort["attempts"] += 1
        if run:
            cohort["runs"].add(run)
        if stored_output(path.parent, meta, known[meta["taskId"]], problems):
            cohort["outputs"].add(attempt_key(meta))
            scored.add(attempt_key(meta))
    expected = len(plan["taskIds"]) * len(plan["arms"]) * plan["repeats"]
    if found != expected:
        problems.append(f"{root}: {found} stored attempts, the plan lists {expected}")


def verify(recorded, published, tasks):
    targets = {task["id"]: task["target"] for task in tasks["tasks"]}
    cohorts, scored, problems = {}, set(), []
    for root in sorted(path for path in recorded.iterdir() if path.is_dir()):
        read_experiment(root, targets, cohorts, scored, problems)

    findings = {}
    for attempt in published["attempts"]:
        score = attempt.get("score")
        if score is None:
            continue
        flagged = len(score["findings"]) > 0
        if score["hasFinding"] != flagged or score["findingCount"] != len(score["findings"]):
            problems.append(f"{attempt_key(attempt['meta'])}: finding flag does not match its findings")
        findings[attempt_key(attempt["meta"])] = flagged
    if set(findings) != scored:
        problems.append("published scored attempts differ from the stored outputs")

    rows = {cohort_key(arm): arm for arm in published["arms"]}
    if set(rows) != set(cohorts):
        problems.append("published cohorts differ from the stored experiments")
    for key in sorted(set(rows) & set(cohorts)):
        row, cohort = rows[key], cohorts[key]
        stale = sum(findings.get(output, False) for output in cohort["outputs"])
        counts = {"attempts": cohort["attempts"], "completedOutputs": len(cohort["outputs"]), "outputsWithFinding": stale}
        for name, value in counts.items():
            if row[name] != value:
                problems.append(f"{key} {name}: published {row[name]}, recalculated {value}")
        for name, value in wilson(stale, len(cohort["outputs"])).items():
            shown = row["interval95"][name]
            if (shown is None) != (value is None) or (value is not None and abs(shown - value) > 5.1e-5):
                problems.append(f"{key} {name}: published {shown}, recalculated {value}")
        if row.get("ciRuns", []) != sorted(cohort["runs"]):
            problems.append(f"{key}: published CI runs differ from the stored runs")
    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("recorded", type=Path, help="directory of sealed experiments")
    parser.add_argument("published", type=Path, help="data JSON written by npm run leaderboard")
    parser.add_argument("--tasks", type=Path, default=Path("benchmarks/agent-staleness/tasks.json"))
    arguments = parser.parse_args()
    problems = verify(arguments.recorded, load(arguments.published), load(arguments.tasks))
    print(json.dumps({"discrepancies": problems}, indent=2))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
