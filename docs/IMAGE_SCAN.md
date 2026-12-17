---
title: Scan a container image
description: Check the observed operating system, runtime and packages in a Linux container image against Ebb.
---

# Scan a container image

Offing reads the filesystem recorded in the image's layers, including files replaced or removed by later layers. The target image is never started. Offing checks the observed components against the selected local Ebb data and emits the regular scan report and severity gate.

## CLI

```sh
# Use the local Docker image store; this does not pull a missing image.
offing scan image:node:24-trixie-slim

# Explicitly allow a pull first. Pin a digest for a reproducible scan.
offing scan image:node:24-trixie-slim --image-pull --json

# Export one platform, then scan without Docker or registry access.
docker image save --platform linux/amd64 node:24-trixie-slim > image.tar
offing scan --image image.tar --format sarif --fail-on high
```

`image:<ref>` uses the Docker CLI and the configured Docker daemon. Use a local daemon to scan local references offline. `--image-pull` needs registry access on the daemon and uses Docker's configured credentials. Offing's archive reader and Ebb lookup run locally after acquisition.

Use a single-image, single-platform Linux archive from `docker image save`; a gzip-compressed archive also works. Archives produced by `docker export` have no image configuration or layer manifest. The reader skips links rather than following them, and reads only supported metadata. Archive scanning needs no Docker socket.

## Offing Docker image

Mount the archive read-only. Make it readable by the scanner's container user, or run the scanner with your host user ID as below. The Offing scanner image must already be available locally for an offline run:

```sh
docker run --rm --network none --read-only \
  --user "$(id -u):$(id -g)" \
  -v "$PWD/image.tar:/workspace/image.tar:ro" \
  ghcr.io/velella-sh/offing:0.1.3 scan --image image.tar --json
```

## GitHub Action

Pass the archive path relative to the Action's `path`, or an `image:<ref>` available in Docker on the runner. For registry acquisition, set `image-pull: "true"` explicitly and authenticate to private registries before running Offing.

```yaml
- uses: velella-sh/offing@v0.1.3
  with:
    image: image.tar
    fail-on-severity: high
    sarif: "true"
```

The `image` input uses scan mode and is incompatible with `sbom`, `paths`, and `release-gate-days`. Image findings appear in the report and SARIF with image-relative evidence locations; they do not create annotations against checked-out repository files.

## Coverage and evidence

Offing reads `os-release`, installed APK and dpkg package records, npm package manifests, and Python distribution metadata. Node.js and Python versions can come from installed distribution packages or from version metadata in the image configuration with a corresponding binary present; the latter also covers Go. Offing uses the image's recorded OS rather than inferring it from a mutable tag.

JSON includes `image.target` and `image.components`: the observed package URL, version, kind, location, and Ebb status. `no-data` means no applicable lifecycle answer for that observation. Coverage depends on the metadata left in the filesystem and on the selected Ebb bundle, so zero findings do not certify support for the image. `image-config.json` is the logical location of the saved image configuration, and locations within the filesystem are relative to the image root.
