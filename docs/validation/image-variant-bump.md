# Upgraded sample images build

Published `@velella/offing@0.1.4` on the samples in [`tests/fixtures/image-variant-bump`](../../tests/fixtures/image-variant-bump/README.md), run on 2026-12-24 with Docker 29.9.3, for [#1449](https://github.com/velella-sh/offing/issues/1449). The patches from `offing fix . --json` applied cleanly with `git apply`.

| File | Before | After | Check |
| --- | --- | --- | --- |
| `alpine.Dockerfile` | `node:20-alpine3.19` | `node:22-alpine3.23` | `docker build` passed |
| `debian.Dockerfile` | `debian:bullseye-slim` | `debian:bookworm-slim` | `docker build` passed |
| `slim.Dockerfile` | `node:20-bullseye-slim` | `node:22-bookworm-slim` | `docker build` passed |
| `compose.yaml` | `node:20-alpine` | `node:22-alpine` | `docker compose run --rm web` printed `v22.24.0` |
| `k8s/deployment.yaml` | `node:20-bookworm-slim` | `node:22-bookworm-slim` | `docker pull` passed |
