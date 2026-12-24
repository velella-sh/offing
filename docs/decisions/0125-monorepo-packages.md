# 0125: Count the packages a finding reaches in a monorepo

## Context

A monorepo scan listed findings for the repository as a whole. A risk in a package that everything depends on looked
the same as one in a leaf. The `scan`, SARIF and MCP outputs are public contracts.

## Decision

Workspaces are read from declared files only: `package.json`, `pnpm-workspace.yaml`, `lerna.json`, `turbo.json`,
`nx.json` with `project.json`, Cargo `[workspace]`, `go.work` and `[tool.uv.workspace]`. No build tool runs.

In a repository with workspace packages each finding carries `affectedPackages`: the packages holding its
declaration or a usage, plus every package that depends on them. `packages` names the holding ones. A finding
outside every package reaches `0`. Human reports rank by that count after exposure and group findings by package.
`scan --package <name>` keeps one package's own findings, and its gates judge only those. JSON order stays by id.

## Consequences

The schema changes are additive, and a repository without workspaces prints what it did before. Dependencies that
only source code or a build tool's inference reveals are not counted, such as Nx edges from imports.
