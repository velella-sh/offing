---
title: "CI adoption proposals"
description: "Build and review an Offing CI proposal for an immutable repository snapshot."
---

# CI adoption proposals

Preview a managed GitHub Actions workflow with `offing init --ci observe --dry-run`. Use `--yes` to write the workflow. Observe reports findings without a failure threshold. Protect scans changes introduced by a pull request and gates at high severity. Enforce scans the checkout and uses a committed `.offing-baseline.json` when present. To remove an intact managed workflow, use `offing init --ci remove --dry-run` and then rerun with `--yes`. Offing reports conflicts if the managed workflow has been edited.

To prepare evidence and a proposed patch without changing the source checkout:

```sh
offing setup . --proposal --output ./proposal
offing setup owner/repo --proposal --public-snapshot --output ./proposal
```

The public snapshot flag opts into a GitHub read. Local proposals use the committed Git tree. A ready proposal includes `workflow.patch`, `findings.md`, `benchmark.json`, `validation.json`, and `pull-request.md`. A refusal or inconclusive result produces only `decision.json`. Rerunning into the same directory removes the earlier proposal files and keeps every other file. Offing stops instead of overwriting same-named files it did not write. The JSON files follow [adoption proposal v1](SCHEMAS.md). Contribution restrictions and existing installations are checked before recommending a workflow. Remote duplicate pull request status remains unknown when it was not inspected.

Supply `--replay-evidence report.json` to attach a local policy replay for the same base, Offing version and data version. `benchmark.json` reports `status: "present"`, or `status: "absent"` with `reason: "not-supplied"`. Static validation checks the generated workflow and reversible edit in a disposable snapshot. Review the patch and verify native CI in the target repository before opening a pull request.
