---
title: "GitLab CI/CD Catalog"
description: "Maintainer runbook for publishing the GitLab component to the CI/CD Catalog."
---

# GitLab CI/CD Catalog

Maintainer runbook for publishing the [GitLab component](../GITLAB.md) to the CI/CD Catalog. The root `.gitlab-ci.yml` tests the component on every pipeline and publishes a catalog release when a `vX.Y.Z` tag is pushed.

## One-time setup

1. Create a public GitLab project and give it a description (the Catalog requires one).
2. Create a personal access token with only the `write_repository` scope, from an account that is Maintainer of the project (project access tokens need a paid tier on GitLab.com), and store it in this repository as the `GITLAB_SYNC_TOKEN` Actions secret. The [GitLab sync](../../.github/workflows/gitlab-sync.yml) workflow, which the Release workflow calls once the package is on npm, then pushes each `v*` release (the tagged commit as `main`, plus the tags) to `gitlab.com/velella-sh/offing`. Ordinary merges are not synced. GitLab's free tier has no pull mirroring, hence the push. In the GitLab project, set the default branch to `main`.
3. Turn on **Settings → General → Visibility, project features, permissions → CI/CD Catalog project**.
4. Confirm the project root has `templates/offing.yml` and `README.md`.
5. After the first sync, turn on **Allowed to force push** for `main` under **Settings → Repository → Protected branches**. Release tags sit on their own branches, so the next sync is not a fast-forward.
6. Renew the token before it expires.

## Release

1. Tag `vX.Y.Z` on GitHub as usual (see the release checklist). The sync workflow pushes the tagged commit as `main`, and the tag, to GitLab.
2. The `publish` job creates the release `X.Y.Z` (no `v`, as the Catalog requires), which lists the version in the Catalog.
3. Open the Catalog entry and check the inputs table renders and that the usage snippet works in a scratch project:

```yaml
include:
  - component: $CI_SERVER_FQDN/velella-sh/offing/offing@X.Y.Z
```

The component's default `version` input must equal the `offing` version published to npm for the same tag; `tests/gitlab-component.test.ts` enforces this.
