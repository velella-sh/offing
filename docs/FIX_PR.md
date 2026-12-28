---
title: Scheduled lifecycle fix pull requests
---

# Scheduled lifecycle fix pull requests

Copy [the workflow template](https://github.com/velella-sh/offing/blob/main/templates/workflows/offing-fix-pr.yml) into `.github/workflows/`. The template targets `v0`, the moving major tag of the current release line. The feature needs an Action release that includes the [fix PR inputs and outputs](https://velella.sh/offing/spec/action/v1/). Run it from the default branch each Monday or manually through **Run workflow**.

The job needs `contents: write` for the fix branch and `pull-requests: write` for its pull request. The repository must allow GitHub Actions to create pull requests. The template checks out full history so Offing can inspect every branch-only commit. With a shallow checkout, Offing fetches the missing history before inspecting an existing fix branch.

- `fix-pr: "true"` opens or refreshes one pull request from `offing/fixes`. A run without applicable patches closes the bot's open PR.
- Before raising an action's major version, the run compares `action.yml` of both versions. A step that passes an input the new version removed keeps its version and is listed under refusals; a changed input is listed under warnings.
- `fix-pr-labels` accepts a comma-separated list of existing labels. Successful creation and update add them alongside existing labels.
- `fix-pr-url` and `fix-pr-number` identify the pull request opened, refreshed or closed by the current run.

The pull request begins with its evidence table, then lists patches by fixer, refusals with context commands, and the receipt and `offing.verify-result.v1` document. The workflow run links the full verify JSON, patch and fix plan with refusals as one artifact. GitHub retains it for 14 days.

The body also shows [merge confidence](spec/merge-confidence/v1.md): the age and downloads of each npm or PyPI target version, and each migration's success rate in public receipts. Every number links to its source, and a signal without data reads "not enough data". Review the changes and run the suggested checks before merging.

A later run updates the bot branch only when all its extra commits match the bot's recorded author, committer and fix subject. An explicit Git lease rejects a branch changed after inspection. A human commit causes a notice on the open PR. Fork runs and rejected writes are explained in the job summary.

[Offing's dry-run workflow](https://github.com/velella-sh/offing/blob/main/.github/workflows/offing-fix-pr.yml) runs a read-only fix plan on Offing's tracked files and reports the result in the job summary. It excludes the intentionally outdated test fixtures, examples and benchmark outputs. The [recorded dogfood run](https://github.com/velella-sh/offing/actions/runs/46095880332) also exercised opening and updating one fixture PR through a local Git remote and simulated GitHub responses. Download `acc-fix-pr-evidence-1` from the run's **Artifacts** section while it is available to inspect the fixture's verification result, patch, fix plan and summary.

## Auto-merge a verified fix

Off by default. List the fixers you trust, as named in the pull request under each patch, in the workflow or in `.offing.json`. The input wins when both are set.

```yaml
with:
  fix-pr: "true"
  auto-merge: runtime-pins,runtime-upgrade
  github-token: ${{ secrets.OFFING_FIX_TOKEN }}
```

```json
{ "autoMerge": ["runtime-pins", "runtime-upgrade"] }
```

Offing turns on GitHub's auto-merge for the commit it pushed, and only when:

- the re-scan resolves a finding and its verdict is `passed`, so nothing remains or is new;
- every fixer behind the change is in the list;
- the default branch requires at least one status check, in branch protection or a ruleset;
- the run is inside [`pullRequests.window`](#limit-when-and-how-many-pull-requests-open), when one is set.

It never calls the merge endpoint: GitHub merges only when every required check and review passes. Offing runs no tests, so make your test job a required check. A red check that is not required does not stop the merge.

The repository needs **Allow auto-merge**. Use a personal access token or GitHub App token: pull requests opened with the job's `GITHUB_TOKEN` start no workflows, so their required checks never pass and nothing merges.

Limits:

- The window limits when auto-merge is turned on. GitHub may merge later, when the checks or reviews pass.
- The re-scan does not apply `.offing.json` `ignore` or `baseline`, so suppressed findings count as new and keep auto-merge off.
- Updating a pull request turns existing auto-merge off first. A commit someone with write access pushes afterwards merges with it until the next run turns it off.

## Limit when and how many pull requests open

Add `pullRequests` to `.offing.json`. Every key is optional; without the block nothing changes.

```json
{
  "pullRequests": {
    "window": { "days": ["mon", "tue"], "start": "09:00", "end": "17:00", "timezone": "Europe/Berlin" },
    "maxOpen": 3,
    "groupBy": "ecosystem"
  }
}
```

The fix pull request, the weekly Autopilot and `offing upgrade --pr` (also as an issue comment) read it from the checkout.

- `window`: a pull request is opened only on these `days` and from `start` up to, not including, `end`. The zone is UTC unless `timezone` names an IANA zone. A window cannot cross midnight. Schedule the workflow inside it: a run outside it opens nothing, and nothing queues it for later.
- `maxOpen`: no pull request is opened while this many of the repository's own `offing/` branches have an open pull request.
- `groupBy`: `all` (default) keeps one fix pull request. `ecosystem` opens one per detector that has a fix, on `offing/fixes-<detector>`, and closes the combined one. `offing upgrade` moves one target, so it is one ecosystem already.

A limit only stops opening or reopening. An open pull request is still refreshed, and a stale one closed. With several fix pull requests, the `fix-pr-url` and `fix-pr-number` outputs name the first one opened or refreshed, and the artifact holds every plan.

Under `ecosystem`, Autopilot runs the wave once per detector, on `offing/autopilot/<wave>-<detector>`. Each run has its own tests, proof and `budget.run`, so the cost limit applies per ecosystem. A replay recording that edits files of several ecosystems does not fit a split wave; use a live driver.

After switching `groupBy` back to `all`, close the per-ecosystem pull requests yourself.

## Upgrade a runtime in one pull request

```bash
offing fix --runtime node --pr
```

In the Action, set `fix-runtime: node` (or `python`, `go`). It opens or updates one pull request on `offing/runtime-<name>` under the same conditions as `fix-pr`, and replaces the fixes pull request for that run. `setup-*` inputs and CI matrices live in workflow files, which the job's own `GITHUB_TOKEN` cannot change, so pass a `github-token` with **Workflows** write access. See [the command reference](CLI.md#fix) for what is rewritten.

## Rescue workflows broken by the Node 20 removal

One pull request per repository, on `offing/actions-rescue`, fixes old actions, `set-output` and `save-state`, artifact v3, and end-of-life `container:` and `services:` images. What has no exact automatic fix, such as a database major or an action with no newer release, is listed as a warning with its reason.

```bash
offing fix --actions --pr                  # the checkout of the default branch
offing fleet my-organization --actions --pr
```

Both use `GITHUB_TOKEN`, `GH_TOKEN` or `gh auth login`, and push with your Git credentials for a checkout. For an organization, or on a schedule, copy [the rescue workflow](https://github.com/velella-sh/offing/blob/main/templates/workflows/offing-actions-rescue.yml). The job's own `GITHUB_TOKEN` cannot change workflow files: create a GitHub App or fine-grained token with **Contents**, **Pull requests** and **Workflows** write access to only those repositories, and store it as `OFFING_RESCUE_TOKEN`. To rescue one repository instead, drop `actions-rescue-organization` and check the repository out with the same token first.

## Example receipt from a sandbox run

A workflow run in a private GitHub sandbox built the Action from Offing commit `4a7f627c` and opened a pull request that replaced `MAINTAINER` with an authors label in `Dockerfile`. The run uploaded `offing-fix-pr-1` with the patch, fix plan, and verification result. A second run updated the same pull request. The pull request and artifact are available to sandbox members.

![GitHub Fix PR receipt showing one resolved finding, two remaining, and zero introduced](https://velella.sh/offing/assets/fix-pr/sandbox-receipt.png)

| Resolved | Remaining | Introduced |
| --- | --- | --- |
| 1 | 2 | 0 |

The receipt was **Partially resolved**. Two notices about the future Node.js 24 end-of-life date remained in the sandbox workflows, so the verification result reported `failed`. The suggested commands were `not-run`. The workflow succeeded at opening the pull request and uploading its evidence. Review the remaining findings and run your project's checks before merging.

## Cooldown

`cooldown` in `.offing.json` holds back releases that are too new for `fix`, `upgrade` and Autopilot:

```json
{ "cooldown": 30 }
```

A target is selected only when Ebb dates its release at least that many days back, and the pull request says why.
Ebb dates Node.js and Python release lines, and versions of the npm packages its release table covers. A runtime
patch release, a Go or Java release, an image tag, an action release or a package outside the table has no date, so it
is not selected and the refusal gives that reason. See [decision 0122](decisions/0122-cooldown.md).
