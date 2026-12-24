---
title: "Forgejo and Gitea"
description: "Run the Offing Action in Forgejo Actions and Gitea Actions, including Codeberg, with a pull request comment and commit status."
---

# Forgejo and Gitea

The Offing Action runs in Forgejo Actions (including Codeberg) and Gitea Actions. It detects the
server from the runner's `FORGEJO_ACTIONS` or `GITEA_ACTIONS` variable, then posts one pull request
comment and an `offing` commit status with that server's API.

## Add the workflow

Copy [`templates/forgejo/offing.yml`](../templates/forgejo/offing.yml) to
`.forgejo/workflows/offing.yml` (Forgejo) or `.gitea/workflows/offing.yml` (Gitea). This is the full
sample:

```yaml
# Offing lifecycle scan for Forgejo Actions and Gitea Actions, including Codeberg.
# Copy to .forgejo/workflows/offing.yml (Forgejo) or .gitea/workflows/offing.yml (Gitea).
# Offing comments on the pull request and sets the "offing" commit status with this server's API.

name: Offing

on:
  pull_request:
  push:
    branches: [main]
  schedule:
    - cron: "0 4 * * 1"
  workflow_dispatch:

jobs:
  lifecycle:
    # Use a label your runner offers. The job needs a Linux container engine for `container`.
    runs-on: ubuntu-latest
    container: node:24-bookworm
    steps:
      # Full URLs, because these servers resolve a short `uses:` against their own action mirror.
      - uses: https://github.com/actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7
        with:
          persist-credentials: false
      - uses: https://github.com/velella-sh/offing@v0.1.4
        with:
          fail-on-severity: high
          fail-on-eol: "true"
          fail-within: "30"
          pr-comment: "true"
          upload-report: "false"
```

The comment and status need an Offing release after 0.1.4; pin that release when it is published.

## What the runner needs

- A runner label that matches `runs-on`, with a container engine for `container`.
- Network access to github.com to fetch the two actions, or a mirror of them that you point `uses:` at.
- A job token that may comment on pull requests and set commit statuses. The default token of a run
  does, except for pull requests from forks: those get the report in the job log and summary only.

## The token

Offing sends `github-token` only to `GITHUB_API_URL`, and only when it is on the same origin as
`GITHUB_SERVER_URL`. Otherwise it drops the token, warns, and posts nothing.

## Not available on these servers

- `suggest-fixes`: review comments use a different API. The run says it skipped them.
- Report, badge, SARIF, receipt, and other artifact uploads: the upload actions support GitHub only,
  so those steps are skipped. Step outputs still name the files.
- Features that open pull requests or use GitHub's GraphQL API (`fix-pr`, `autopilot`,
  `agent-review`) are not tested there.

## Verification

The [Forgejo acceptance workflow](../.github/workflows/forgejo.yml) starts a pinned Forgejo and
runner in Docker, runs this sample on a pull request, and checks the comment and status. Run it
locally with Docker:

```bash
npm run build && npm run build:action && node .github/scripts/acc-forgejo.ts
```

After a release, add `--action https://github.com/velella-sh/offing@vX.Y.Z` to verify the published
version. Gitea is not part of the automated run.
