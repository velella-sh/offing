---
title: Run Autopilot in GitHub Actions
description: Configure a guarded migration workflow and review the proof behind its wave pull requests.
---

# Run Autopilot in GitHub Actions

Copy [`templates/workflows/offing-autopilot.yml`](https://github.com/velella-sh/offing/blob/main/templates/workflows/offing-autopilot.yml)
into your repository's `.github/workflows/` directory. Review the proposed test commands with `offing doctor --tests`
and commit the approved argument arrays in `.offing.json`.

When the installed Offing package includes this template, you can copy the
matching file from `node_modules/@velella/offing/templates/workflows/`.
The template uses `velella-sh/offing@v0`, the moving major tag of the current release line.

```json
{"autopilot":{"tests":[["npm","test"]]}}
```

Use a project whose approved tests can run in the pinned offline Docker environment.
[Review runner detection and offline dependencies](TEST_RUNNERS.md).

The template gives only the migration job `contents: write`, `issues: write` and `pull-requests: write`. The repository must also
allow GitHub Actions to open pull requests. Use the job's GitHub Actions token so future runs can recognize its
pull requests. Install the pinned Claude CLI shown in the template. Set the GitHub
secret named in the `agent-key-secret` setting (or the `OFFING_ACTION_AUTOPILOT_SECRET_NAME` environment variable, as the template does) and map that one secret into the Action step as
`OFFING_ACTION_AUTOPILOT_KEY`. Dispatch the workflow on the default branch. Enable the commented weekly schedule
after the repository owner approves it and the provider spend limit.

To exercise the path with zero provider cost, set the `agent` setting to `replay` and point `autopilot-recording` at a committed
`offing.agent-replay.v1` JSON recording. Replay uses the pinned container and requires no provider key.
Both drivers use the same [Autopilot guardrails](AUTOPILOT_SAFETY.md).

## Bound a run

Set the run and turn limits in `autopilot.budget.run` and `autopilot.budget.turn` in the committed
`.offing.json`. Both accept `wallTimeMs`, `turns`, `tokens`, and `costCents`. A run defaults to
300,000 milliseconds and 100 US cents. The Job Summary lists the effective limits
and recorded usage. Approve a provider-side spending limit before a real Claude run.

Before enabling a schedule, manually dispatch on the default branch and review the Job Summary,
the verification verdict and the proof artifact. Leave the `autopilot-open-red` setting at its default
`false` so stopped migrations stay out of pull requests. The run can still provide reviewable
proof and logs for a stopped wave with edits.

## When a wave does not turn green

A run that ends without green tests, for example because a budget limit was reached, opens no pull request unless
the `autopilot-open-red` setting is `true`. It records the stop reason, test status, budget used and run limit in one issue per
wave, titled `Offing Autopilot: wave <wave> did not turn green`. Later stopped runs update that issue, and a green run
closes it. Without `issues: write` the run logs a warning instead.

To stop the schedule, comment out `schedule:` in the workflow file, or disable the workflow:

```bash
gh workflow disable offing-autopilot.yml
```

## Review a wave

Each wave publishes to `offing/autopilot/<wave>`. When the bot still owns that branch and pull request, the next
run updates the same open pull request. A human commit stops branch updates. Once a wave verifies with no edits,
Offing closes its stale bot pull request. A stopped run with edits and verification evidence can open a draft
when `autopilot-open-red` is enabled.

Read the result, test claims and budget in the pull request and Job Summary. The body includes the migration proof
or its SHA-256 and a link to the workflow artifacts. Download the proof and logs from the run, check out the
recorded head, then verify the receipt. `offing verify` accepts the proof file and is the same check as
`offing proof verify`.

```bash
offing verify ./offing-proof.json --repo ./project
```

This checks the commit range, finding counts, changed-path counts and log digests. It does not scan again. To repeat
the before and after comparison yourself, run `offing scan . --json > before.json` on the base commit, check out the
head and run `offing receipt . --before before.json --format verify-result`.

The [Action v1 contract](spec/action/v1.md#autopilot) lists the input defaults, outputs and exit behavior.

## Verify the packed workflow

In the [hosted replay check](https://github.com/velella-sh/offing/actions/runs/47543989021), Package
Smoke installed the packed manual workflow in a clean fixture repository. A local Git remote and
a GitHub API fixture handled pull request operations. The run used no provider key for replay.

Download `offing-autopilot-fixture-evidence` from the run's artifacts. Artifacts expire after
14 days. A maintainer can dispatch Package Smoke with `autopilot_action_only: true` to
generate a fresh copy. Compare
`done/offing-proof.json` and `stopped/offing-proof.json`. The first records one resolved
lifecycle finding and a passing approved test. The second records a failed approved test after
the lifecycle finding cleared. Both include the test log digest and recorded cost. The replay
covers the workflow's safety and proof behavior. The published Action still needs a manual
dispatch in a clean GitHub consumer, and the guide's live example depends on an approved rollout.
