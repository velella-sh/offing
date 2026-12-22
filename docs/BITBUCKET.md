---
title: "Bitbucket Pipelines"
description: "Run the pinned Offing Docker image in Bitbucket Pipelines with lifecycle gates, image scanning, and JSON reports."
---

# Bitbucket Pipelines

Offing ships a pinned Bitbucket Pipelines template at
[`integrations/bitbucket/bitbucket-pipelines.yml`](../integrations/bitbucket/bitbucket-pipelines.yml).
It runs the published Offing Docker image `ghcr.io/velella-sh/offing:0.1.2` with Bitbucket's
built-in `docker` service, scans the checked-out repository, and writes the JSON report before the
severity and lifecycle gates decide the step result.

## Add the step

Copy the step into your `bitbucket-pipelines.yml`, or set the same variables in the repository:

```yaml
- step:
    name: Offing lifecycle scan
    image: docker:27-cli
    services:
      - docker
    script:
      - |
        docker run --rm --network none -v "$BITBUCKET_CLONE_DIR:/workspace:ro" \
          ghcr.io/velella-sh/offing:0.1.2 scan /workspace --fail-on high --fail-on-eol --fail-within 30 --json > offing-report.json
```

The template defaults `fail-on` to `high`, enables `--fail-on-eol`, and sets `--fail-within` to
`30` days. Override `OFFING_FAIL_ON`, `OFFING_FAIL_ON_EOL`, `OFFING_FAIL_WITHIN`, and
`OFFING_PATH` with Bitbucket repository variables; an empty `OFFING_FAIL_WITHIN` disables the
upcoming-deadline window.

## Image scans and reports

Set `OFFING_SCAN_IMAGE` to an image archive under the clone (for example `image.tar`) to scan it
with the same gates. The step runs Offing in a container without a Docker daemon, so pass an
archive path, not `image:<ref>`. The step writes `offing-report.json` and, when an image is
scanned, `offing-image-report.json` as artifacts even when a gate fails.

The scan runs with `--network none` and reads only the mounted checkout. The only network use is
the runner pulling the pinned image; no repository content leaves the runner. If the GHCR package
is private, log in to `ghcr.io` in a preceding step with a token that can read packages:
`echo "$GHCR_TOKEN" | docker login ghcr.io -u "$GHCR_USER" --password-stdin`.

No live Bitbucket account is configured in the Offing repository, so the monthly acceptance run
simulates this template in its declared `docker:27-cli` runner image and records that it was
simulated. See [Integration detection](INTEGRATIONS.md) for the regular expressions tools can use to
detect this template in repositories.
