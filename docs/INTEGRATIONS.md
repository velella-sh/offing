---
title: "Integration detection"
description: "Detection patterns and snippets tool builders use to recognize Offing in CI configuration and documentation."
---

# Integration detection

Tool builders such as catalogs and repository scanners can recognize Offing from the repository
contents. The canonical patterns are published in
[`integrations/detection-patterns.json`](../integrations/detection-patterns.json) and tested
against every pinned CI template and every integration example on this page.

## Detection patterns

| Integration | Pattern | Matches |
| --- | --- | --- |
| GitHub Action and repository | `\bvelella-sh/offing\b` | `uses: velella-sh/offing@v0.1.4`, reusable workflow `uses`, GitLab component paths |
| npm package | `@velella/offing` | `npx @velella/offing scan`, `@velella/offing@0.1.4` |
| CLI scan | `\boffing\s+scan\b` | `offing scan . --fail-on high`, `npx --yes @velella/offing scan` |
| Container image | ``\bghcr\.io/velella-sh/offing(?:[:@][^\s'"`]+)?`` | `ghcr.io/velella-sh/offing:0.1.4` |

Use the patterns on file text, not on executed output. A repository may match more than one pattern
when it uses several integrations.

## Platform snippets

Each pinned template is documented on its platform guide; these are the shortest snippets that
identify Offing in each platform's configuration.

### GitHub Actions

```yaml
- uses: velella-sh/offing@v0.1.4
  with:
    fail-on-severity: high
    fail-on-eol: "true"
    fail-within: "30"
```

See the [GitHub Action guide](GITHUB_ACTION.md) and
[`templates/workflows/offing.yml`](../templates/workflows/offing.yml).

### Forgejo Actions and Gitea Actions

See the [Forgejo and Gitea guide](FORGEJO.md) and
[`templates/forgejo/offing.yml`](../templates/forgejo/offing.yml).

### GitLab CI/CD

```yaml
include:
  - component: $CI_SERVER_FQDN/velella-sh/offing/offing@0.1.4
    inputs:
      fail_on_severity: high
      fail_on_eol: "true"
      fail_within: "30"
```

See the [GitLab guide](GITLAB.md) and [`templates/offing.yml`](../templates/offing.yml).

### Bitbucket Pipelines

```yaml
- step:
    name: Offing lifecycle scan
    image: docker:27-cli
    script:
      - docker run --rm ghcr.io/velella-sh/offing:0.1.4 scan /workspace --fail-on high --fail-on-eol --fail-within 30
```

See the [Bitbucket Pipelines guide](BITBUCKET.md) and
[`integrations/bitbucket/bitbucket-pipelines.yml`](../integrations/bitbucket/bitbucket-pipelines.yml).

### Azure Pipelines

```yaml
steps:
  - template: integrations/azure-pipelines/offing.yml
    parameters:
      failOn: high
      # Runs ghcr.io/velella-sh/offing:0.1.4 through Docker.
```

See the [Azure Pipelines guide](AZURE_PIPELINES.md) and
[`integrations/azure-pipelines/offing.yml`](../integrations/azure-pipelines/offing.yml).

### Jenkins

```groovy
sh 'docker run --rm --network none -v "$WORKSPACE:/workspace:ro" ghcr.io/velella-sh/offing:0.1.4 scan /workspace --fail-on high'
```

See the [Jenkins guide](JENKINS.md) and
[`integrations/jenkins/Jenkinsfile`](../integrations/jenkins/Jenkinsfile).
