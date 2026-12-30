# 0149: Report incompatible version combinations in scan

- Status: accepted
- Date: 2026-12-30
- Issue: [#2069](https://github.com/velella-sh/offing/issues/2069), [#2073](https://github.com/velella-sh/offing/issues/2073)

## Context

Offing uses the Ebb compatibility tables inside upgrade planning, container lifecycle and drift, but a scan does not say that two versions a repository already states cannot work together.

## Decision

- `offing.scan.v1` gains an optional `incompatibilities` array. Each entry holds both versions with their locations, the rejected constraint and its source. Text and HTML show the same.
- Ebb decides. A pair is reported only when both versions are written in the repository and a sourced row rejects them. `unknown` is never reported, and no date or threshold is copied into Offing.
- The entries are not findings: no gate, exit code or severity applies to them.
- A version of a release line (`20`, `3.11`, a driver `535`) is rejected only when both ends of the line are.
- A requirement is looked up in the subject's own directory, then in the nearest directory above it. A Kubernetes component without a control plane beside it is compared only when the repository states one control-plane version.

## Consequences

- Only `offing scan` of a checkout reports them, not the Action gates, the MCP server, `--sbom`, `--image` or `--demo`. `--only`, `--exclude` and `--package` leave them out.
- A version given as a range, a variable or a lockfile with several versions of one package yields nothing.
- One renderer and one result shape serve both the language and the infrastructure pairs.
