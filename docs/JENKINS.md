---
title: "Jenkins"
description: "Run the pinned Offing Docker image from a Jenkinsfile with lifecycle gates, image scanning, and JUnit reports."
---

# Jenkins

Offing ships a pinned Jenkinsfile template at
[`integrations/jenkins/Jenkinsfile`](../integrations/jenkins/Jenkinsfile). It runs the published
`ghcr.io/velella-sh/offing:0.1.4` image on an agent with Docker installed, scans the workspace, and
keeps JUnit results even when the gate fails the build.

## Add the stage

Use the template as your `Jenkinsfile`, or merge its `Offing lifecycle scan` stage into an
existing pipeline:

```groovy
sh '''
  docker run --rm --network none -v "$WORKSPACE:/workspace:ro" \
    ghcr.io/velella-sh/offing:0.1.4 scan /workspace --fail-on high --fail-on-eol --fail-within 30 --format junit > offing-report.xml
'''
```

The Jenkins parameters default to `OFFING_FAIL_ON=high`, `OFFING_FAIL_ON_EOL=true`,
`OFFING_FAIL_WITHIN=30`, `OFFING_PATH=.`, and an empty `OFFING_SCAN_IMAGE`. Set
`OFFING_SCAN_IMAGE` to an image archive under the workspace and the stage images that target with
the same gates into `offing-image-report.xml`. The scan runs inside the Offing container without a
Docker daemon, so pass an archive path, not `image:<ref>`.

The `post { always { junit ... } }` block publishes `offing-report.xml` and
`offing-image-report.xml`. The scan runs with `--network none` against a read-only workspace mount;
the only network use is the agent pulling the pinned image. If the GHCR package is private, log in
to `ghcr.io` on the agent before the stage with a token that can read packages:
`echo "$GHCR_TOKEN" | docker login ghcr.io -u "$GHCR_USER" --password-stdin`.

No live Jenkins controller is configured in the Offing repository, so the monthly acceptance run
simulates this template on its Ubuntu agent with Docker and records that it was simulated. See
[Integration detection](INTEGRATIONS.md) for the regular expressions tools can use to detect this
template in repositories.
