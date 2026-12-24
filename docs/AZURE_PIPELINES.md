---
title: "Azure Pipelines"
description: "Run the pinned Offing Docker image from an Azure Pipelines step template with lifecycle gates, image scanning, and JUnit reports."
---

# Azure Pipelines

Offing ships a pinned Azure Pipelines step template at
[`integrations/azure-pipelines/offing.yml`](../integrations/azure-pipelines/offing.yml). It runs
the published `ghcr.io/velella-sh/offing:0.1.5` image on a Docker-enabled agent (Microsoft-hosted
Ubuntu agents include Docker), scans the checked-out repository, and publishes JUnit results even
when the gate fails.

## Add the step template

Copy the template into your repository and reference it from `azure-pipelines.yml`:

```yaml
# Runs the pinned ghcr.io/velella-sh/offing:0.1.5 image through Docker.
steps:
  - template: integrations/azure-pipelines/offing.yml
    parameters:
      failOn: high
      failOnEol: true
      failWithin: "30"
      scanImage: image.tar # optional image archive under path
```

The template parameters are `path`, `failOn`, `failOnEol`, `failWithin`, `scanImage`,
`version`, and `reportName`. `failOn` defaults to `high`, `failOnEol` defaults to `false`,
`failWithin` and `scanImage` default to empty, and `version` defaults to the pinned image release.
The scan uses the lifecycle data bundled with that pinned image. The JUnit report defaults to
`offing-junit.xml` and is published under the Tests tab with `PublishTestResults@2`.

## Gates, image scans, and Docker

The step passes `--fail-on`, `--fail-on-eol` when enabled, and `--fail-within` to
`offing scan`. Set `scanImage` to an image archive under `path` and the image is scanned with the
same gates into `offing-image-junit.xml`. The scan runs inside the Offing container without a
Docker daemon, so pass an archive path, not `image:<ref>`.

The step uses `docker run --rm --network none`, so the scan itself makes no network requests and
reads only the read-only workspace mount. Only pulling the pinned image uses the network. If the
GHCR package is private, log in to `ghcr.io` in a preceding step with a token that can read
packages: `echo "$GHCR_TOKEN" | docker login ghcr.io -u "$GHCR_USER" --password-stdin`.

No live Azure DevOps account is configured in the Offing repository, so the monthly acceptance run
simulates this template on the Ubuntu runner and records that it was simulated. See
[Integration detection](INTEGRATIONS.md) for the regular expressions tools can use to detect this
template in repositories.
