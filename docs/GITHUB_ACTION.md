---
title: "GitHub Action"
description: "A reusable Action that scans the checked-out repository locally, annotates findings, compares against a baseline, and enforces a severity gate."
---

# GitHub Action

Offing's reusable Action scans the checked-out repository locally, emits GitHub annotations for findings, compares against an optional baseline, enforces a severity gate, and writes the versioned JSON result.

Use `image` in scan mode to apply the same severity gate and reports to a Linux image. See [Scan a container image](IMAGE_SCAN.md) for tarball and Docker runner examples.

Coming from Ebb's deprecated `fail-on` input? See [Migrate the Ebb Action gate](https://velella.sh/offing/guides/from-ebb-action/).

## What it looks like

One comment per pull request, updated in place on every re-run, with the severity counts, the top findings, and their exact location. Each row links to the source the rule cites, so a reviewer can check the claim before changing code.

![Offing pull request comment showing severity counts and the top lifecycle findings with file locations](assets/screenshots/pr-comment.webp)

## Pull-request workflow

```yaml
name: Offing

on:
  pull_request:

permissions:
  contents: read

jobs:
  lifecycle:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: velella-sh/offing@v0.1.6
        with:
          upload-report: "false"
```

Version tags provide stable release references. Pin a full commit SHA when your threat model requires immutable third-party action references. A release tag points at a commit that carries the compiled Action bundle, which the release chain builds onto a `release/<tag>` branch and never rebuilds, so the Action runs without installing anything and a tag you pinned keeps doing what it did. [Releasing](internal/RELEASING.md#action-bundles-on-release-tags) explains why the bundle is not on `main`.

## Pinned starter template, gates, and image scans

[`templates/workflows/offing.yml`](../templates/workflows/offing.yml) is the pinned starter
template for a repository or an organization's workflow gallery. It scans pull requests and
pushes, runs weekly, and includes the lifecycle gates `fail-on-eol: "true"` and
`fail-within: "30"` with `fail-on-severity: high`. Its `workflow_dispatch` input `image` scans an
image archive under the repository or `image:<ref>` from Docker when supplied, using the Action's
`image` input instead of the checkout. See [Scan a container image](IMAGE_SCAN.md) for archive and
registry details.

## Reusable workflow (one `uses:` line)

Organizations that want the same scan in every repository without copying checkout and Action steps can call the reusable workflow instead. It checks out the caller, runs Offing with the common inputs, and needs only `contents: read`. The Action version is pinned inside the workflow file, so pinning the workflow pins the scanner.

```yaml
name: Offing

on:
  pull_request:
  push:
    branches: [main]
  schedule:
    - cron: "0 4 * * 1"
  workflow_dispatch:

permissions:
  contents: read

jobs:
  lifecycle:
    uses: velella-sh/offing/.github/workflows/offing-reusable.yml@main
    with:
      baseline: .offing-baseline.json
      fail-on-severity: high
```

> The reusable workflow example follows `main`. Pin the workflow commit SHA for a fixed revision. The workflow pins its own scanner.

Every workflow input is optional. The wrapper preserves the defaults shown below.

| Workflow input | Default | Meaning |
| --- | --- | --- |
| `path` | `.` | Repository root or subdirectory to scan. |
| `paths` | empty | Multi-line list of directories or globs relative to `path`. |
| `baseline` | empty | Baseline path relative to `path`. |
| `baseline-warn-days` | `14` | Warn when a baseline suppression expires within this many days. |
| `on-expired` | `resurface` | `resurface` or `fail` after a suppression's `expires` day. |
| `min-support-days` | empty | Warn on lines whose support ends within this many days. |
| `fail-on-severity` | empty | Starting in 0.1.3, uses the repository's `failOn`, then `none`. Set `high` explicitly to retain the previous default. |
| `fail-on-eol` | `false` | Fail on known deadlines on or before the current UTC date. |
| `fail-within` | empty | Fail on known future deadlines within this many whole days (0–3650, inclusive). |
| `mode` | empty | `scan` or `diff`; empty runs `diff` on pull requests and `scan` otherwise (diff mode checks out full history here). |
| `annotations` | empty | `changed`, `all`, or `none`; empty keeps the Action default. |
| `report-name` | `offing-report` | Artifact name when `upload-report` is true. |
| `upload-report` | `true` | Upload the JSON report as an Actions artifact. |
| `attribution` | `true` | Credit Offing in the job summary. |

The workflow exposes these result outputs (`report-path`, `finding-count`, `has-new-findings`, `highest-severity`, `next-eol-date`, `findings-json`) so a later job can branch on them. Use the Action directly for optional features such as PR comments, code scanning, or badge uploads.

To offer a starter workflow in the Actions "New workflow" gallery, copy [`templates/workflows/`](https://github.com/velella-sh/offing/tree/main/templates/workflows) into that repository's `workflow-templates/` directory. See [Organization rollout](ORG_ROLLOUT.md).

### SHA-pinned actions

Use `velella-sh/offing@v0.1.6` for a fixed release, or resolve that tag to its
full release commit SHA and record the version in a comment:

```yaml
- uses: velella-sh/offing@<release-commit-sha> # v0.1.6
```

In `git ls-remote --tags` output, use the peeled `^{}` line for an annotated
tag or the tag line itself for a lightweight tag. Use `@v0` to follow stable
0.x releases starting with 0.1.3. Pre-releases do not move it.

For the first-party actions covered by Offing, a full 40-character commit pin is classified in this order:

1. A trailing release comment, such as `# v4`, `# v4.1.1`, `# tag=v4.1.1`, or `# version: v4.1.1`.
2. Offing's bundled map of exact release-tag SHAs, when the pin has no trailing comment.

`offing fix --actions` moves a pin to the newest release of the required major recorded in that map, and rewrites the version comment on the same line. The patch warning links the release tag so you can check the SHA. A pin is left alone when its current SHA or the target SHA is not recorded, or when its comment disagrees with the map.

```yaml
- uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
```

A malformed, ambiguous, or conflicting comment is not replaced by a map lookup: Offing reports it as `invalid-version-comment`. A SHA absent from the bundled map is reported as `unknown-sha`. These references are not lifecycle findings, so they do not affect severity gates or annotations.

The uploaded JSON report records the total in `unclassified.count` and lists each reference with its action, SHA, reason, and workflow location under `unclassified.references`. CLI text output adds a one-line count when any exist. Classification uses only repository contents and the bundled map; scans make no network requests.

Create and commit the baseline locally when existing findings are accepted:

```bash
npx @velella/offing baseline . --output .offing-baseline.json
```

A baseline entry can also say why a finding is accepted and until when. These fields are all optional, so a baseline written without them keeps working, and they never change which findings are suppressed:

```json
{ "fingerprint": "…", "ruleId": "nodejs.runtime.eol-20", "path": "package.json",
  "owner": "platform-team", "reason": "Upgrade tracked in PLAT-12", "created": "2026-10-17", "expires": "2027-01-31" }
```

`owner` and `reason` are non-empty text (up to 500 characters); `created` and `expires` are calendar dates (`YYYY-MM-DD`), and `expires` is not before `created`. An entry with a malformed field makes the baseline fail to load, with the entry's position in the message. The schema is [`schemas/baseline.v1.schema.json`](../schemas/baseline.v1.schema.json). **Expiry warnings.** When a scan uses a baseline, every suppression that matched a finding and expires within the next 14 days is listed in the scan's diagnostics (and as a `warning` on the Action run), soonest first, with its owner and reason:

```text
Baseline suppression expires in 5 days (2026-10-22): nodejs.runtime.eol-18 at package.json (owner: platform-team; reason: Upgrade tracked in PLAT-12).
```

Change the window with `--baseline-warn-days <n>` on `offing scan` or the `baseline-warn-days` Action input (0 to 365). The comparison day is today in UTC; `--today YYYY-MM-DD` sets it explicitly, which makes a run reproducible; suppression dates are compared only with that day.

**After `expires`.** A suppression is in force through its `expires` day and expired from the next day. An expired suppression stops hiding its finding: the finding is reported again, and the diagnostics say which suppression expired, how long ago, and its owner and reason. What happens beyond that is a policy, `--on-expired` on `offing scan` or the `on-expired` Action input:

| Policy | Behavior |
| --- | --- |
| `resurface` (default) | The finding is back in the results and is judged by the usual severity gate. |
| `fail` | The finding is back, and the scan also fails (the CLI exits 1, the Action fails the job) if any suppression has expired, even when the finding is below the gate. |

Only entries with an `expires` can expire, so a baseline written before these fields behaves exactly as before. A finding stays hidden while at least one of its suppressions is in force.

**Seeing what a baseline does.** A scan that uses a baseline never hides suppressions silently. `offing scan --json` adds a `suppressions` object to the result (and `scan.v1.schema.json` documents it): how many findings the baseline hid, the day it compared with, and the `expiring` and `expired` suppressions with their rule, path, `expires` day, owner, and reason. The text report ends its findings with a line such as `Baseline: 3 findings suppressed, 1 expiring within 14 days, 0 expired.`, the Action's job summary shows the same line and a table of the expiring and expired suppressions, and the MCP `scan_repository` tool returns the object when it is given a `baseline`. A scan without a baseline has no `suppressions` field.

**Upgrading needs no migration.** A baseline written by an earlier version (the `offing.baseline.v1` schema, with only `fingerprint`, `ruleId`, and `path`) loads and suppresses exactly what it always did; a test loads a baseline written by the published 0.1.0 against the current scanner. Fingerprints do not depend on the new fields, so adding an owner or reason to an existing entry by hand does not change what it suppresses. A newer release can report findings that an older baseline never recorded (for example a rule added since); those appear as new, which is the point of a baseline.

The Action then annotates and gates only findings not represented by that baseline.

## Chat and webhook digests

`offing scan --format slack`, `--format teams`, and `--format webhook` print a JSON payload to standard output. Offing only renders the payload and never sends it: the network call belongs to a step you write, so the scan itself stays offline.

- `slack` is a Slack incoming-webhook message: a fallback `text`, a header, a counts summary, and one section per finding. It fits Slack's 50-block and 3,000-character section limits.
- `teams` is a Microsoft Teams message with an Adaptive Card (version 1.4) for a Teams workflow webhook.
- `webhook` is a generic JSON payload (`schemaVersion: "offing.webhook.v1"`) with a count per severity and every finding, for any system that accepts JSON.

The chat formats list at most 20 findings, most severe first, and say how many were left out; `webhook` lists them all. Output is deterministic, with no timestamps in the chat formats.

Pipe the payload into your own webhook step. The URL lives in a secret, and the step runs only where you choose:

```yaml
- uses: actions/checkout@v7
- run: npm ci   # your project must already depend on offing
- name: Post digest to Slack
  if: always()
  run: npx --no-install offing scan . --format slack | curl -sS -X POST -H "Content-Type: application/json" --data @- "$SLACK_WEBHOOK_URL"
  env:
    SLACK_WEBHOOK_URL: ${{ secrets.SLACK_WEBHOOK_URL }}
```

Use `--format teams` with a Teams workflow URL, or `--format webhook` with any endpoint, in the same way.

## What the Action lists by default

In scan mode the job summary, pull request comment, and annotations rank findings by use in code and deadline, and leave out packages with no source usage, saying how many. Gates, outputs, and reports cover every finding. Set `show-all: true` to list them all. The rules are in [exposure ranking v1](spec/exposure/v1.md).

## Inputs and outputs

The [v1 contract](spec/action/v1.md) defines every input and output, the exit
status, the permissions each feature needs, and which files are written or
uploaded. The contract version describes the interface. Git refs in the
examples select published releases. The examples below use `v0.1.1`, which
uploads the JSON report by default. Releases implementing the v1 contract
keep it on the runner unless you set `upload-report: true`.

The job summary shows how many findings there are per severity, the ten most severe findings with their location and a link to the evidence each one cites, the age of the lifecycle data, and a warning when the data is stale. When there are more than ten findings, it says how many more there are; the JSON report artifact lists them all.

![Offing Actions job summary listing severity counts and the top lifecycle findings with evidence links](assets/screenshots/job-summary.webp)

### Branching on results

The outputs describe the findings that remain after baseline comparison, so a later step can act on them without reading the report. Every value is empty or `false` when nothing remains.

| Output | Example value | Meaning |
| --- | --- | --- |
| `has-new-findings` | `true` | `true` when at least one finding remains, `false` otherwise. |
| `highest-severity` | `critical` | The most severe remaining level, or empty when there are none. |
| `next-eol-date` | `2026-09-23` | The earliest deadline among the remaining findings, or empty when none is dated. |
| `findings-json` | `[{"id":"…","ruleId":"…","severity":"high","title":"…","path":"package.json","line":4,"deadline":"2026-09-23"}]` | The remaining findings as one compact JSON array. |

The scan step must pass for the steps after it to run, so this example sets `fail-on-severity: none` and leaves the decision to the later steps:

```yaml
- uses: velella-sh/offing@v0.1.6
  id: offing
  with:
    fail-on-severity: none
- name: Note new findings
  if: steps.offing.outputs.has-new-findings == 'true'
  run: echo "Offing found new findings; highest severity is ${{ steps.offing.outputs.highest-severity }}."
- name: Warn about the next deadline
  if: steps.offing.outputs.next-eol-date != ''
  env:
    NEXT_EOL: ${{ steps.offing.outputs.next-eol-date }}
  run: echo "The next end of life is $NEXT_EOL."
- name: List finding ids
  run: echo '${{ steps.offing.outputs.findings-json }}' | jq -r '.[].id'
```

In diff mode the same outputs cover only the findings the pull request introduces, so `findings-json` lists what the pull request added rather than the whole backlog.

### Monorepo paths

Monorepos should not need one job per package. Set `paths` to a multi-line list of directories or globs under `path`. Offing scans each match, writes one combined JSON report and SARIF, and adds one job-summary section per package. `fail-on-severity` is evaluated across all packages together.

```yaml
- uses: actions/checkout@v7
- uses: velella-sh/offing@v0.1.6
  with:
    paths: |
      packages/*
      apps/web
    fail-on-severity: high
```

Literals must exist and be directories. A glob that matches nothing fails the Action. `*` and `?` stay inside one path segment; `**` crosses segments. Diff mode ignores `paths` and compares the whole pull request checkout instead.

High and critical findings become error annotations, medium findings become warnings, and low or informational findings become notices. The gate is evaluated independently from annotation level.

### Pull request comment

Set `pr-comment: true` to add a [lifecycle countdown](PR_COMMENT.md) and a findings summary to your pull request. Offing updates the same comment on each re-run. The scan itself stays offline; only posting the comment calls the GitHub API.

```yaml
permissions:
  contents: read
  pull-requests: write
steps:
  - uses: actions/checkout@v6
    with:
      fetch-depth: 0
  - uses: velella-sh/offing@v0.1.6
    with:
      pr-comment: "true"
```

For fork pull requests, Offing writes the same report to the job summary and skips the comment.

### Agent-authored pull requests

In `mode: diff`, Offing checks changed JavaScript, TypeScript, Python, Go, Java and C# source lines for deprecated and removed APIs using Ebb's source usage rules. It also checks new direct npm dependencies in changed manifests, including standalone packages inside a repository. Findings use the pull request head commit and point to the source or declaration line.

The job summary and the existing optional PR comment include a **Stale choices this agent introduced** section when Offing recognizes an agent. The section records which signal matched and lists the finding location, replacement and evidence. Offing checks the PR author login, a recognized branch prefix in the base repository, and recognized `Co-authored-by` trailers in up to 256 commits reachable from head and absent from base. Branch and trailer matches are heuristics and grant no permissions. Scanning uses local Git objects and stays offline.

`agent-authors` takes a comma-separated list of logins. The default covers GitHub's Copilot coding agent (`Copilot`), Jules (`google-labs-jules[bot]`), Devin (`devin-ai-integration[bot]`), OpenAI Codex cloud (`chatgpt-codex-connector[bot]`), and Claude (`claude[bot]`). Matching ignores case and a leading `@`. Set `agent-authors: none` to turn the section off, or name the logins your agents author with.

Set `verify-agent-committers: "true"` and give the job `pull-requests: read` to include the bot-committer signal. After the offline scan, the Action checks up to 250 commits through GitHub and accepts a matching bot account only when GitHub verifies the commit signature and the commit is in the scanned Git range. If metadata is unavailable, the usual attribution signals still apply.

Set `agent-review: "true"` in diff mode with a GitHub bot token and `pull-requests: write` to review a recognized agent’s pull request from the same repository. Offing checks bot committers and posts on added or changed lines. An inline comment includes the replacement, evidence and days left when available. Findings without an inline location stay in the local report. The default `review-event: comment` submits an informational review. Set `review-event: request-changes` to ask for changes explicitly.

Install the [same-repository review template](https://github.com/velella-sh/offing/blob/main/templates/workflows/offing-agent-review.yml) in `.github/workflows/` and pin a released Action commit with these inputs. It grants `contents: read` for Git history and `pull-requests: write` for the review. The template scans open, non-draft PRs from the same repository without retaining checkout credentials or running project scripts. It posts informational reviews with the severity gate disabled. Set a severity threshold separately if you want the check to block a merge. [See the hosted agent review example](AGENT_REVIEW.md).

An inline comment offers a suggestion when a deterministic codemod can complete the fix in one block of changed lines. It says when no such suggestion is available. The comment names the finding’s JSON migration packet in the run’s `offing-agent-migration-packets-<attempt>` artifact. Packets use repository-relative paths, omit matched source excerpts, and are retained for 14 days. If `pr-comment` is also enabled, its countdown and findings list omit entries successfully posted in the inline review. The job summary and machine-readable report still include every finding.

On a rerun, Offing updates the bot’s existing finding comments, resolves its threads for findings that disappeared, and submits a review only for new inline comments or a newly requested change decision. Manual and other bots’ threads stay in place. Serialize concurrent runs for the same PR in your workflow to keep overlapping runs from creating the same new thread.

### Reviews for fork pull requests

Install both [the signal template](https://github.com/velella-sh/offing/blob/main/templates/workflows/offing-agent-review-scan.yml) as `.github/workflows/offing-agent-review-scan.yml` and [the fork review template](https://github.com/velella-sh/offing/blob/main/templates/workflows/offing-agent-review-fork.yml) on the default branch. In both jobs use the same full release commit SHA that supports `fork-review-mode`.

The `pull_request` workflow signals a fork PR with an empty permission set. The separate `workflow_run` workflow validates GitHub’s workflow, run, repository and current PR metadata. Its read-only job fetches Git objects, copies only regular file blobs into a private scratch directory, and scans those files with caching disabled. The writer accepts a bounded plan from that job and rechecks the originating run and exact PR revisions before changing GitHub. It never fetches fork objects, checks out code, or downloads a fork artifact. The template posts informational comments and can offer deterministic suggestions. Migration packet artifacts remain part of the same-repository review flow.

Ambiguous, draft, closed, or changed PRs receive no fork review. Fork snapshots exceeding 5,000 regular files or 64 MiB also receive no review.

### Comment commands

Set `commands: "true"` and run the Action on `issue_comment` so a reviewer can ask about a finding or accept it without leaving the pull request. A short workflow of its own is enough; it can sit next to the scan workflow:

```yaml
name: Offing commands

on:
  issue_comment:
    types: [created]

permissions:
  contents: read
  pull-requests: write

jobs:
  answer:
    if: github.event.issue.pull_request != null
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        with:
          ref: refs/pull/${{ github.event.issue.number }}/head
      - uses: velella-sh/offing@v0.1.6
        with:
          commands: "true"
```

`/offing explain <finding-id>` replies with the finding, its location, replacement and deadline, the affected usages, and a link to every source. Take the id from an annotation's `Finding:` line, or from `offing scan . --json`.

`/offing ignore <finding-id> <reason>` replies with a baseline entry that is ready to review and commit, for example:

```json
{ "fingerprint": "…", "ruleId": "nodejs.runtime.eol-20", "path": "package.json",
  "reason": "Upgrade tracked in PLAT-12", "created": "2026-10-29", "expires": "2027-01-27" }
```

Nothing is pushed. The reviewer adds the entry to the file named by the `baseline` input (`.offing-baseline.json` when it is empty) and commits it. The entry hides the finding until `expires`, 90 days after the reply; after that the finding is reported again, and `on-expired: fail` fails the job as well.

Comment text is untrusted input. Offing reads the first line that starts with `/offing`, parses it, and never evaluates it; file paths and ids from the comment are rendered as code, never as links. A reply is written only when the comment's `author_association` is `OWNER`, `MEMBER`, or `COLLABORATOR`; a command from anyone else, or a comment on an issue rather than a pull request, is skipped and logged as a notice. The finding comes from a local scan of the checked-out pull request head, so the scan stays offline and runs no repository code. Each reply carries a hidden marker and is updated on a re-run instead of being posted twice.

### Upgrade on demand

`/offing upgrade <name> <version>` on an issue or pull request opens a ready pull request that moves a runtime, image or direct npm package to that version (see [`offing upgrade`](CLI.md#upgrade) for what each one changes). It is a separate opt-in, `upgrade-command: "true"`, because it pushes a branch. Copy [offing-upgrade.yml](../templates/workflows/offing-upgrade.yml); it needs its own workflow, since it must check out the default branch, not the pull request head.

- The job needs `contents: write` and `pull-requests: write`, and `issues: write` to reply to a command on an issue.
- Only a commenter GitHub reports as having `write` or `admin` permission on the repository can run it. Anyone else is skipped and logged as a notice.
- The comment is untrusted input: exactly a name and a version from a narrow alphabet are read, and neither reaches a shell.
- A target the lifecycle data marks end of life is upgraded with a warning.
- A pull request opened with the workflow's `GITHUB_TOKEN` does not start other workflows, and that token cannot push changes to `.github/workflows/`. Pass a GitHub App or personal access token as `github-token`, and give the same token to `actions/checkout`, when the upgrade must run checks or edit workflows.
- The repository setting "Allow GitHub Actions to create and approve pull requests" must be on for `GITHUB_TOKEN`.

## Lifecycle tracking issue

Set `tracking-issue: true` to keep one issue that lists what ends soon, without gating a build. On `schedule` and `workflow_dispatch` runs the Action finds the issue by a hidden marker, updates it, or creates it. Findings are sorted by end-of-life date with a link to the exact file and line, and a "Changed since the last run" table names what appeared and what is gone. When a scan finds nothing, the issue closes with an explanatory body; the next run that finds a lifecycle risk reopens it.

```yaml
name: Offing lifecycle tracking
on:
  schedule:
    - cron: "0 7 * * 1" # Mondays 07:00 UTC
  workflow_dispatch:
permissions:
  contents: read
  issues: write
concurrency:
  group: offing-tracking-issue
  cancel-in-progress: false
jobs:
  track:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: velella-sh/offing@v0.1.6
        with:
          tracking-issue: "true"
          fail-on-severity: none # the issue is the signal; do not fail the schedule
```

The marker is a hidden HTML comment, so the issue body stays readable and a re-run recognizes its own issue. The previous run's findings live in another hidden marker; that snapshot is how the next run says what changed. Do not edit or delete the markers: without them the next run creates a new issue. The scan stays offline; only updating the issue calls the GitHub API, and the job needs `issues: write`. Pull request tokens are read-only, so the input acts only on `schedule` and `workflow_dispatch` runs.

The Action looks for its issue among the 1,000 most recently updated issues. On a repository with more issue activity than that while the tracking issue is closed, it can fall outside the window and a second issue is created; delete one and the next run updates the other. GitHub caps issue bodies at 65,536 characters, so the findings table is shortened when needed while the hidden snapshot keeps tracking every finding; if even the shortened body would exceed the cap, the Action logs a warning and leaves the issue unchanged.

## Pull request diff mode

### Default mode

Starting in Offing 0.1.6, leaving `mode` empty runs `diff` on pull request events and `scan` on every other event. Earlier releases default to `scan`. Setting `sbom`, `image`, `paths`, `baseline` or `release-gate-days` keeps `scan`.

To migrate: nothing is needed to get the new behavior. A severity or date gate now judges only what the pull request adds; set `mode: scan` if it must keep failing on findings already in the repository.

A default `actions/checkout` is shallow, so diff mode fetches the base and head commits from `origin` itself. If that fails (for example with `persist-credentials: false` on a private repository), the default mode scans the checkout with a warning, and `mode: diff` fails; `fetch-depth: 0` avoids both.

`finding-count` and the severity gate cover every finding in the checkout. On a busy repository that backlog grows, so reviewers cannot see which findings a pull request actually introduced. `mode: diff` fixes that: the Action scans the pull request base and head refs with the same engine as `offing diff`, and the gate, annotations, badge, comment, and summary count only what the pull request introduced. Findings the pull request fixes are listed in a "Fixed by this pull request" table in the summary and the pull request comment.

```yaml
steps:
  - uses: actions/checkout@v7
    with:
      fetch-depth: 0   # diff mode archives the base and head SHAs from git objects, so fetch their history
  - uses: velella-sh/offing@v0.1.6
    with:
      mode: diff
```

The base and head come from the `pull_request` event payload (`pull_request.base.sha` and `pull_request.head.sha`); the comparison stays offline — both refs are unpacked with `git archive` and scanned locally. Outside a `pull_request` event, or when the payload lacks those SHAs, the Action logs a notice and runs a regular scan instead. The baseline input does not apply in diff mode: it describes accepted findings in the whole repository, not in one pull request, and the Action says so with a notice. Because the gate judges only introduced findings, a pull request that adds a deprecated package fails and one that only edits documentation passes.

Annotations on untouched files are noise, so diff mode annotates only findings on lines the pull request added or changed and counts the others in one summary line with a link to the full report. The gate, the severity counts, the badge, the comment, and the JSON report still cover every introduced finding. Set `annotations: all` to annotate every introduced finding, or `annotations: none` to emit no annotations at all. Scan mode defaults to `all`; an explicit `annotations: changed` there falls back to `all` with a notice because there is no pull request range.

### Suggested fixes

Set `suggest-fixes: true` with `mode: diff` to let a reviewer accept a fix with one click instead of reading migration notes. For findings on lines the pull request added or changed that `offing fix` can repair deterministically, the Action posts one review whose comments each contain a `suggestion` block, so GitHub's **Apply suggestion** rewrites the line. Findings without a deterministic fix get no suggestion; the scan, the gate, and the report are unchanged.

```yaml
permissions:
  contents: read
  pull-requests: write
steps:
  - uses: actions/checkout@v7
    with:
      fetch-depth: 0   # diff mode archives the base and head SHAs from git objects
  - uses: velella-sh/offing@v0.1.6
    with:
      mode: diff
      suggest-fixes: "true"
```

A re-run updates the review it left instead of adding another: the review body and the comments on the same file and lines are rewritten, and comments whose suggestion no longer applies are deleted. A suggestion at a new line arrives as one more review, because GitHub does not allow adding comments to a submitted review. Pull requests from forks get a read-only token, so the Action logs a notice and posts nothing. The scan itself stays offline; only posting the review calls the GitHub API.

## End-of-life reminder issue

[`examples/lifecycle-watch.yml`](https://github.com/velella-sh/offing/blob/main/examples/lifecycle-watch.yml) is a copyable starter that reminds a team before a deadline without anyone running a scan. Copy it to `.github/workflows/lifecycle-watch.yml`. Every Monday (and on demand) it scans with `min-support-days`, then opens one issue listing each line whose support ends within `WINDOW_DAYS` (default 90). The next run updates that same issue instead of opening another, and closes it when nothing is near its deadline.

The scan stays offline; only the final step calls the GitHub API. The job needs `contents: read` and `issues: write`, and sets `fail-on-severity: none` so the schedule does not fail. Change `WINDOW_DAYS` or the cron line to taste.

## Scheduled fix pull request

Set `fix-pr: true` on a scheduled workflow to maintain one pull request with deterministic fixes. The [fix PR guide](https://velella.sh/offing/FIX_PR/) links the copyable workflow and documents branch protection, labels, receipts, artifacts, and job summaries. A run with no patches closes the open automation PR when its branch is still bot-owned.

## Permissions and privacy

Only `contents: read` is required. Offing does not need `pull-requests: write` unless you set `pr-comment: true`, `commands: true`, or `suggest-fixes: true`; it then writes one pull request comment, command reply, or review of suggestions, each found again by a hidden marker and updated on every re-run, and needs only `pull-requests: write` for that. Offing does not send repository contents to an Offing backend. Annotations are emitted through runner workflow commands. `tracking-issue: true` needs `issues: write`; it updates one issue, also found by a hidden marker, and touches nothing else. With `fix-pr: true` it also needs `contents: write` (to push `offing/fixes`) and `pull-requests: write` (to open, update, or close the fix pull request).

The bundled scan is local and deterministic. When `upload-report` is `true`, the official `actions/upload-artifact` adapter sends `offing-report.json` to GitHub and retains it for 14 days. The report can contain repository-relative paths, matched source excerpts, dependency versions, and lifecycle evidence. Repository administrators should apply normal Actions artifact access controls or disable uploading for sensitive repositories.

Forked pull requests receive the same read-only scan behavior; no repository secrets are required.

With default inputs the Action gives a full result with a read-only token and no outbound network after install: the findings, annotations, outputs, local report and job summary are written on the runner. Check out with `fetch-depth: 0` so diff mode does not need to fetch the pull request commits; without it and without network, the run warns and scans the whole checkout. A comment or commit status that cannot be posted is a notice or warning, never a failed scan. The `Zero permission` workflow of this repository checks this on every pull request.

## README badge

Set `upload-badge: true` to generate `offing-badge.json` and `offing-badge.svg` and upload the
`offing-badge` artifact, even when the severity gate fails. The `badge-path`
output lets a later step publish the same file. This is opt-in and does not grant
the Action write access or make network requests during the scan.

The badge reads `offing | clean`, or `offing | 3 high` when findings remain.
The message counts findings **after baseline comparison** and names the highest
remaining severity. It does not say a repository is risk-free: suppressed findings
are excluded, and the severity gate can pass while lower-severity findings remain.
`stale` means the lifecycle data is old (appended as `· stale` when findings remain),
and `expired` means a baseline suppression expired under `on-expired: fail`. Colors
come from the Offing palette: Verified Green for clean, muted amber for low and
medium, red for high and critical.

`offing-badge.svg` is the finished badge with the Offing mark. The
[Shields.io endpoint format](https://shields.io/badges/endpoint-badge) file,
`offing-badge.json`, holds `schemaVersion`, `label`, `message`, `color`, and
`labelColor`, for use with `img.shields.io/endpoint` when you want a different
Shields style.

Actions artifacts require authentication, so their download URLs cannot be used
as public Shields endpoints. For a public README, publish the JSON to a public
URL, such as a dedicated branch in a public repository. This example reserves
the `offing-badge` branch for the generated file; only trusted pushes to `main`
and manual runs on `main` may publish. No pull-request code gets a write token.
Use the default branch name of your repository if it is different.

```yaml
name: Offing badge
on:
  push:
    branches: [main]
  workflow_dispatch:
permissions:
  contents: write
concurrency:
  group: offing-badge
  cancel-in-progress: false
jobs:
  badge:
    if: github.ref == 'refs/heads/main'
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: velella-sh/offing@v0.1.6
        id: scan
        with:
          upload-badge: true
      - name: Publish aggregate badge data
        if: always() && steps.scan.outputs.badge-path != ''
        env:
          BADGE_PATH: ${{ steps.scan.outputs.badge-path }}
          BADGE_SVG_PATH: ${{ steps.scan.outputs.badge-svg-path }}
          GH_TOKEN: ${{ github.token }}
        shell: bash
        run: |
          publish=$(mktemp -d)
          git init "$publish"
          git -C "$publish" remote add origin "$GITHUB_SERVER_URL/$GITHUB_REPOSITORY.git"
          # GitHub CLI is preinstalled on ubuntu-latest.
          gh auth setup-git
          if git -C "$publish" ls-remote --exit-code --heads origin offing-badge; then
            git -C "$publish" fetch --depth=1 origin offing-badge
            git -C "$publish" checkout -b offing-badge FETCH_HEAD
          else
            git -C "$publish" checkout --orphan offing-badge
          fi
          cp "$BADGE_PATH" "$publish/offing-badge.json"
          cp "$BADGE_SVG_PATH" "$publish/offing-badge.svg"
          git -C "$publish" config user.name github-actions[bot]
          git -C "$publish" config user.email 41898282+github-actions[bot]@users.noreply.github.com
          git -C "$publish" add offing-badge.json offing-badge.svg
          if ! git -C "$publish" diff --cached --quiet; then
            git -C "$publish" commit -m "chore: update Offing badge"
            git -C "$publish" push origin HEAD:offing-badge
          fi
```

Then add this to the README, replacing `OWNER` and `REPO`:

```markdown
[![Offing lifecycle findings](https://raw.githubusercontent.com/OWNER/REPO/offing-badge/offing-badge.svg)](https://github.com/OWNER/REPO/actions)
```

Shields and GitHub cache badge images, so updates can take time to appear. The
badge describes the last published scan, not the latest commit or a guarantee of
freshness. A scan that cannot complete emits no new badge; its workflow failure
remains the authoritative status. Schedule trusted scans if you need regular
refreshes. Publishing aggregate counts makes them public; private repositories
can keep the artifact private or deliberately publish only this aggregate file.

## Code scanning

Set `upload-sarif: true` to show findings in the repository's **Security → Code scanning** tab. The Action writes the full SARIF 2.1.0 report to `sarif-path` and hands a separate copy containing only active results to `github/codeql-action/upload-sarif`. Repository scans use the category `offing`; other scan scopes have [separate categories](spec/sarif/v1.md#code-scanning-consumers). The job needs one more permission:

![GitHub code scanning alert opened from Offing SARIF for a deprecated package, with replacement and verification steps](assets/screenshots/sarif-alert.webp)

```yaml
permissions:
  contents: read
  security-events: write

steps:
  - uses: actions/checkout@v7
  - uses: velella-sh/offing@v0.1.6
    with:
      upload-sarif: true
```

The token of a pull request from a fork is read-only, so the upload would fail there. Enable it for pushes and for pull requests from the same repository, for example `upload-sarif: ${{ github.event_name == 'push' }}`. Code scanning is free for public repositories and needs GitHub Code Security on private ones. The SARIF carries only locations and Offing's own rule text, not source content; the mapping is below.

### SARIF output

Set `sarif: true` with a v1-compatible release to generate `sarif-path` using read-only permissions. The same SARIF is available from the CLI, so other CI systems and editors can read it:

```bash
offing scan . --format sarif > offing.sarif
```

Output is deterministic: rules and results are sorted, paths are repository-relative with forward slashes on every platform, and neither the scan time nor the checkout path is written. Two scans of the same commit produce identical files.

| SARIF | Offing |
| --- | --- |
| `tool.driver.name`, `version` | `Offing` and the installed version |
| `rules[].id`, `name` | The lifecycle rule id, for example `github-actions.checkout.node20` |
| `rules[].shortDescription` | The rule title |
| `rules[].help` (`text` and `markdown`) | Replacement, deadline, migration steps, verification commands, and sources |
| `rules[].helpUri` | The first evidence source |
| `rules[].defaultConfiguration.level` | The same level mapping as `results[].level`, for the rule's severity |
| `rules[].properties.tags` | `lifecycle` and the detector id |
| `results[].ruleId`, `ruleIndex` | The finding's rule |
| `results[].level` | `critical` and `high` → `error`; `medium` → `warning`; `low` and `info` → `note` |
| `results[].message.text` | The finding summary, which names the exact reference, such as `actions/checkout@v3` |
| `results[].locations[]` | File path (`uriBaseId` `%SRCROOT%`) and `startLine` when the finding has a line |
| `results[].partialFingerprints["offingFindingId/v1"]` | The finding id, so alerts keep their identity between runs |
| Rule and result `properties.offingLifecycle` | Severity and known deadline, primary evidence URL, and replacement, as defined by the [lifecycle SARIF profile](spec/sarif/v1.md) |

A single-repository scan can also write advisory evidence to `runs[].properties.offingPredictedEol`, separate from the results.

JSON, text, annotations, and SARIF are renderings of the same findings. A finding suppressed by a baseline is absent from all of them.

**Privacy.** SARIF contains no source code: only file paths, line numbers, and Offing's own rule text and evidence links. It is uploaded only when `upload-sarif` is `true`, and then only to GitHub code scanning in the same repository. Nothing is sent to an Offing service.
