# 0117: `offing upgrade` moves a target to a version the user names

- Status: accepted
- Date: 2026-12-23
- Issue: [#1460](https://github.com/velella-sh/offing/issues/1460)

## Context

`fix` only repairs findings, and picks the version itself. Users also want to move a runtime, image or package to a version of their choosing, from the CLI or from a comment.

## Decision

- `offing upgrade <name> <version>` moves Node.js, Python and Go with the `fix --runtime` rewriter and other runtimes with the drift aligners, rewrites image tags, and edits a direct npm dependency. It does not choose versions, so a target that lifecycle data marks end of life is a warning, not a refusal.
- A package upgrade refreshes the lockfile the way [0115](0115-fix-lockfile-runs-package-manager.md) does, in a temporary copy with lifecycle scripts off. It is the second command that may run a package manager and use the network, again only on request. `--pr` uses the network to publish.
- The Action runs `/offing upgrade` only with `upgrade-command: "true"`, only for a commenter whose repository permission GitHub reports as `write` or `admin` (`author_association` does not prove write access), and only from a checkout of the latest default branch.

## Consequences

- Only npm packages declared in the root `package.json` are upgraded as packages; other ecosystems and workspaces are not supported.
- No JSON output, so no schema changes.
