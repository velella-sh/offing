# 0132: Compare action inputs before raising a major version

- Status: accepted
- Date: 2026-12-28
- Issue: [#1867](https://github.com/velella-sh/offing/issues/1867)

## Context

`fix` raises an action's major version from the rule alone. A new major can drop or change an input the workflow passes. Only the action's own `action.yml` says so, and it is not in the repository.

## Decision

- `offing fix --check-inputs` reads `action.yml` of both versions from the GitHub API, each at the commit its tag resolves to. It is off by default, so `fix` stays offline.
- The paths that open a pull request (`--pr` and the Action's `fix-pr`) already use the network and a token, so they always compare.
- Only inputs the step passes are reported. A removed one holds that step's version and is listed as a refusal. A changed `default`, `required` or `deprecationMessage` is a warning.
- A comparison that fails keeps the change and says it was not compared.
- The check runs outside the fixer, which stays offline.

## Consequences

- Actions that only an enterprise host's runner can reach, and private actions the token cannot read, are reported as not compared.
- `migrate`, `autopilot`, campaigns and pull request suggestions do not compare inputs.
