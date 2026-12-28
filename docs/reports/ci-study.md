---
title: CI of 1,000 public repositories
description: How many popular public GitHub repositories have CI jobs that name something already ended or about to end.
---

# CI of 1,000 public repositories

As of 2026-12-28, **621 of 870 (71.4%)** repositories with GitHub Actions jobs have at least one job that is broken or about to break: 544 have a broken job, and 77 more have none yet but one dated within 180 days.

"Broken" means a job names something whose announced end date has arrived. It does not mean the last run failed. The study reads files and runs nothing.

## Repositories

| Measure | Result |
|---|---|
| Sampled | 1000 |
| Scanned | 996 of 1000 (99.6%) |
| With GitHub Actions workflows | 870 of 996 (87.3%) |
| With at least one readable job | 870 of 996 (87.3%) |
| With a broken job | 544 of 870 (62.5%) |
| With a job about to break, and none broken | 77 of 870 (8.9%) |
| With a workflow reference Offing could not classify | 331 of 870 (38.0%) |

## Jobs

Each job counts once, under its earliest dated finding.

| State | Jobs |
|---|---|
| Broken: the date has arrived | 6023 of 27359 (22.0%) |
| About to break: dated within 180 days | 1159 of 27359 (4.2%) |
| Dated later | 2432 of 27359 (8.9%) |
| Not judged: something in the job could not be read | 2017 of 27359 (7.4%) |
| No finding with an end date | 15728 of 27359 (57.5%) |

## What breaks them

Rules behind the broken and about-to-break jobs, most repositories first. A job is listed under its earliest cause only.

| Rule | End date | Repositories | Jobs | Source |
|---|---|---|---|---|
| `github-actions.checkout.node20` | 2026-09-23 | 284 | 3165 | [source](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) |
| `nodejs.runtime.eol-22` | 2027-04-30 | 102 | 527 | [source](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) |
| `nodejs.runtime.eol-20` | 2026-04-30 | 101 | 409 | [source](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) |
| `github-actions.download-artifact.node20` | 2026-09-23 | 85 | 325 | [source](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) |
| `github-actions.runner.ubuntu-22-04` | 2027-04-17 | 83 | 575 | [source](https://github.com/actions/runner-images/issues/14254) |
| `github-actions.upload-artifact.node20` | 2026-09-23 | 78 | 277 | [source](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) |
| `github-actions.build-push-action.node20` | 2026-09-23 | 76 | 148 | [source](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) |
| `github-actions.github-script.node20` | 2026-09-23 | 74 | 217 | [source](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) |
| `github-actions.cache.node20` | 2026-09-23 | 73 | 274 | [source](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) |
| `github-actions.stale.node20` | 2026-09-23 | 56 | 59 | [source](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) |
| `github-actions.action-gh-release.node20` | 2026-09-23 | 55 | 109 | [source](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) |
| `python.runtime.eol-3.10-and-older` | 2026-10-01 | 44 | 113 | [source](https://devguide.python.org/versions/) |
| `python.runtime.eol-3.9-and-older` | 2025-10-31 | 31 | 49 | [source](https://devguide.python.org/versions/) |
| `github-actions.create-github-app-token.node20` | 2026-09-23 | 24 | 105 | [source](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) |
| `github-actions.setup-node.node20` | 2026-09-23 | 23 | 106 | [source](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) |
| `nodejs.runtime.legacy` | 2023-09-11 | 23 | 44 | [source](https://nodejs.org/en/about/eol) |
| `github-actions.login-action.node20` | 2026-09-23 | 22 | 43 | [source](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) |
| `nodejs.runtime.eol-18` | 2025-04-30 | 22 | 39 | [source](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) |
| `github-actions.deploy-pages.node20` | 2026-09-23 | 17 | 18 | [source](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) |
| `github-actions.workflow-command.set-output` | 2022-10-11 | 16 | 36 | [source](https://github.blog/changelog/2022-10-11-github-actions-deprecating-save-state-and-set-output-commands/) |

## Method

- **Sample:** the frozen [State of EOL 2027 cohort](https://github.com/velella-sh/offing/blob/main/benchmarks/state-of-eol/README.md): the 1,000 most-starred public repositories that were not forks or archived and had a push in the previous year. Each is pinned to one default-branch commit.
- **Scan:** Offing 0.1.6 at [`b0fbdb29a845`](https://github.com/velella-sh/offing/commit/b0fbdb29a84586799290b64dd1db1172e02df379) with the bundled Ebb data 0.3.1. It fetches only the files the detectors read and dates each job as `offing scan` does.
- **Raw results:** [`benchmarks/ci-study/raw.json.gz`](https://github.com/velella-sh/offing/blob/main/benchmarks/ci-study/raw.json.gz) holds every repository, commit and job, including failed fetches and their reasons.
- **Repeat:** `npm ci && npm run ci-study` fetches the same commits, judges them on the same date and rewrites the raw results and this page. It needs network access; a GitHub token is optional.

## Limits

- The sample is popular repositories, not all of GitHub. It includes documentation and resource collections.
- Commits were pinned when the cohort was captured. Later fixes are not seen.
- Only GitHub Actions jobs are counted. Other CI systems are not.
- Actions used by other actions are not followed (`--action-tree` was off), and findings inside local composite actions or called workflows are not traced back to the calling job. Both make the counts lower.
- A job with no dated finding is not proven healthy.
- A repository that could not be fetched is left out of the shares and stays in the raw results. A repository deleted or made private since the capture cannot be fetched again.
