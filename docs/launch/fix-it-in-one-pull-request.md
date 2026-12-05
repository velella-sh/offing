---
title: Fix it in one pull request
description: Preview a lifecycle fix, understand a refusal, and inspect the evidence on a fix pull request.
layout: guide
---

# Fix it in one pull request

Install Offing and run these commands from the repository root. [Install Offing](https://velella.sh/offing/INSTALL/)

```bash
offing fix . --dry-run
offing fix . --dry-run --json
```

The first command prints a unified diff. The second returns an `offing.fix.v1` plan with `patches` and `refusals`. Both commands are read-only.

Try the preview on a disposable directory with this `Dockerfile`.

```dockerfile
FROM node:24
MAINTAINER Example Team
ENV MESSAGE hello "world"
```

The patch replaces `MAINTAINER` with `LABEL org.opencontainers.image.authors="Example Team"`. The JSON plan also points to the `ENV` line and explains that its quote makes the rewrite unsafe. Read the refusal before choosing a manual edit and run your project's checks on the final change. The [codemod guide](https://velella.sh/offing/CODEMODS/) describes the supported forms.

## Review the fix pull request

For CI, set up the scheduled workflow once the Action ref that it targets is published. With publishing enabled, the workflow uses one bot branch and updates its existing pull request when another run finds a fix. [Scheduled fix PR guide](https://velella.sh/offing/FIX_PR/) · [Workflow template](https://github.com/velella-sh/offing/blob/main/templates/workflows/offing-fix-pr.yml)

Start with the evidence table in the pull request body. In the verification section, the receipt identifies the selected findings and the verification result names the findings resolved, remaining, or introduced. Open the linked workflow run to download its patch, fix plan, and `offing-verify-result.json`. Check the **Files changed** tab and the reported refusals before you merge.

A real sandbox run applied the `MAINTAINER` rewrite and produced a receipt with one resolved finding, two remaining notices, and zero introduced findings. The [example receipt](https://velella.sh/offing/FIX_PR/#example-receipt-from-a-sandbox-run) shows how the workflow outcome and verification result can differ.

Offing ran a read-only plan on its own files. Its acceptance fixture used a local Git remote and simulated GitHub responses to open and update the same fixture PR. Use the run's **Artifacts** section while `acc-fix-pr-evidence-1` is available. The fixture's verification result records one resolved finding and zero introduced, and `fixture-summary.md` records what happened on the repeat run. [Offing dogfood run](https://github.com/velella-sh/offing/actions/runs/46095880332)
