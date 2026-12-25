# 0128. Remove the interfaces that repeat Ebb's job

Status: Accepted. Supersedes the compatibility window in [0113](0113-ebb-surface.md).

Offing finds and acts; end-of-life answers come from Ebb. The following are removed without a further deprecation period:

- the CLI commands `check`, `lookup`, `recommend`, and `rules lint` (`rules test` stays);
- the MCP tools `check_dependency` and `recommend_version`, which Ebb's `check`, `check_install`, and `pick_version` answer.

The other tools stay. `scan_sbom`, `list_deprecations`, and `explain_deprecation` were marked deprecated in 0113, but they report where a finding sits in a local file or repository, which Ebb's MCP server does not do, so their deprecation notice is removed. `check_snippet` and `agent_guard` are Offing's own guard interfaces.

`offing new-rule` is renamed to `offing new-fixtures`, because it only creates fixtures. The dependency hooks ask `offing guard --protocol` with `failOn: info`, where `block` means that a rule affects the version. The hook warning therefore carries the title, severity, replacement, and first source of that rule.

The library export `checkDependency` and the published `check.v1` and `recommend.v1` schemas stay.
