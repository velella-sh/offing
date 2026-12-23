# 0115: `fix --lockfile` runs a package manager, only on request

- Status: accepted
- Date: 2026-12-23
- Issue: [#1450](https://github.com/velella-sh/offing/issues/1450)

## Context

A transitive end-of-life package is fixed with `overrides`, `resolutions` or `pnpm.overrides`. Without a refreshed lockfile that edit breaks `npm ci` and frozen-lockfile installs, and a new lockfile entry (URL, integrity, its own dependencies) cannot be written offline.

## Decision

`offing fix --lockfile` is the one command that runs npm, pnpm or Yarn Classic and uses the network. Every other command keeps the offline rule, and fixers in the registry keep never running commands.

- The package manager runs in a temporary directory that holds only `package.json` and the lockfile, so no repository `.npmrc`, `.pnpmfile.cjs`, `.yarnrc` or script is loaded. `packageManager` is removed from the copy.
- Lifecycle scripts are turned off.
- A release is chosen only when it is newer than the locked one, outside the lifecycle rule and inside the range of every locked parent. Otherwise the parents and their ranges are reported.

## Consequences

- Registry settings must come from the user's own configuration; a repository `.npmrc` is not read.
- Workspaces and Yarn Berry lockfiles are refused.
- The copied `package.json` and lockfile still decide what the package manager downloads, so pass `--lockfile` only for a repository you would install.
- The GitHub Action does not pass the flag.
