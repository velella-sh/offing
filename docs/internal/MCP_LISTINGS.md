---
title: "MCP directory listings"
description: "Where the Offing MCP server appears in public directories, how each listing stays current, and which account owns it."
---

# MCP directory listings

Where the Offing MCP server appears in public directories, how each listing stays current, and which account owns it. The weekly workflow [`.github/workflows/mcp-listings.yml`](../../.github/workflows/mcp-listings.yml) fetches every checkable listing and compares the shown version to [`server.json`](../../server.json). Scans never use these URLs.

The date is the most recent direct check. A dash means the row has no dated verification or no confirmed npm package, as applicable. To browse the repository documentation through a separate MCP service, use [GitMCP for Offing](https://gitmcp.io/velella-sh/offing).

| Directory | Listing URL | Status | Checked (UTC) | npm package | How it updates | Account owner | Check |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Official MCP Registry | https://registry.modelcontextprotocol.io/v0/servers?search=offing | Listed | 2026-12-05 | `@velella/offing` | Republished per release by the `registry` job in [`publish.yml`](../../.github/workflows/publish.yml) from `server.json` | `arminazimi` GitHub (OIDC / `mcp-publisher`) | Fetches `/v0/servers/io.github.velella-sh%2Foffing/versions/latest` |
| GitHub MCP Registry | https://github.com/mcp/velella-sh/offing | Requested, listing URL returns 404 | 2026-12-05 | — | Manual onboarding, then versions sync from the official Registry | GitHub curation; request from `arminazimi` | HTTP status of the listing URL |
| VS Code / Copilot MCP gallery | https://github.com/mcp/velella-sh/offing | Uses the pending GitHub MCP Registry entry | 2026-12-05 | — | Same GitHub MCP Registry entry; no separate publish step | Same as GitHub MCP Registry | Same check as GitHub MCP Registry |
| Docker MCP Catalog | https://hub.docker.com/mcp | [Submission closed without merging](https://github.com/docker/mcp-registry/pull/6199); catalog source returns 404 | 2026-12-05 | — | Catalog pins a commit in `servers/offing/server.yaml` | `arminazimi` GitHub (upstream PR author) | Raw `servers/offing/server.yaml` on `main` when present |
| Glama | https://glama.ai/mcp/servers/velella-sh/offing | Listing URL returns 404 | 2026-12-05 | — | Continuous re-index of public MCP servers; claim needs a browser sign-in | Maintainer Glama account (`arminazimi`) | Listing page body for a semver |
| PulseMCP | https://www.pulsemcp.com | Unverified | — | — | Ingests the official Registry when submissions reopen ([#189](https://github.com/velella-sh/offing/issues/189)) | None yet (paused) | Skipped until listed |
| mcp.so | https://mcp.so | Unverified | — | — | Maintainer form submission; review queue ([#189](https://github.com/velella-sh/offing/issues/189)) | Maintainer mcp.so account | Skipped until listed |
| Smithery | https://smithery.ai | Unverified | — | — | HTTP/MCPB directory; the previous publishing flow shut down | — | Skipped |
| Cursor Directory | https://cursor.directory | Unverified | — | — | Plugin gallery | — | Skipped |
| Cline MCP Marketplace | https://cline.bot/mcp-marketplace | Unverified | — | — | GitHub issue on [cline/mcp-marketplace](https://github.com/cline/mcp-marketplace) | `arminazimi` GitHub | Skipped until listed |
| MCP Market | https://mcpmarket.com | Unverified | — | — | Maintainer submission ([#189](https://github.com/velella-sh/offing/issues/189)) | Maintainer account | Skipped until listed |
| LobeHub | https://lobehub.com/mcp | Unverified | — | — | Maintainer submission ([#189](https://github.com/velella-sh/offing/issues/189)) | Maintainer account | Skipped until listed |
| awesome-mcp-servers | https://github.com/punkpeye/awesome-mcp-servers | Unverified | — | — | Upstream PR ([#188](https://github.com/velella-sh/offing/issues/188)) | `arminazimi` GitHub | Skipped until listed |
| mcpservers.org | https://mcpservers.org | Unverified | — | — | Upstream listing ([#188](https://github.com/velella-sh/offing/issues/188)) | Maintainer account | Skipped until listed |
| Context7 | https://context7.com/velella-sh/offing | Repository URL returns 404 | 2026-12-05 | — | Repository indexing | — | Manual |
| DeepWiki | https://deepwiki.com/velella-sh/offing | Indexing unverified (HTTP 429) | 2026-12-05 | — | Repository indexing | — | Manual |
| GitMCP | https://gitmcp.io/velella-sh/offing | Repository documentation page available | 2026-12-05 | — | Reads public GitHub repository documentation | — | Manual |
| HostedMCP | https://hostedmcp.org/servers/velella-sh/offing | Public MCP listing | 2026-12-05 | `@velella/offing` | Indexes public repository metadata | Directory operator | Manual |
| VerifyMCP | https://verifymcp.io/servers/velella-sh-offing/velella-offing | Public npm package listing | 2026-12-05 | `@velella/offing` | Scans the published npm package | Directory operator | Manual |
| mcpcost | https://mcpcost.ulehla.dev/s/io.github.velella-sh/offing | Public MCP probe report | 2026-12-05 | `@velella/offing` | Probes the package from the official Registry | Directory operator | Manual |

The official registry published [`@velella/offing@0.1.1`](https://registry.modelcontextprotocol.io/v0/servers/io.github.velella-sh%2Foffing/versions/0.1.1) on 2026-11-12 at 08:47:51.506722 UTC.

When the weekly check finds a listing whose shown version differs from `server.json`, it writes the mismatches into the job summary and opens one tracking issue (or updates the open one) so a maintainer can republish or chase the directory.

## Agent Skill directory

The [skills.sh entry](https://www.skills.sh/velella-sh/offing/offing) lists the published `offing` Skill from `velella-sh/offing`. A direct check on 2026-12-05 confirmed the repository and Skill in the install command.

## GitHub repository metadata

The [repository About section](https://github.com/velella-sh/offing) uses the description approved in the [maintainer decision](https://github.com/velella-sh/org/blob/c23e4c2f20189061c2059e08369ad1c83eb737b7/offing/DECISIONS.md#L11).

> Finds deprecated and end-of-life runtimes, packages and GitHub Actions, with a source for every finding. Runs locally, in CI, or inside your coding agent.

The public topics include `end-of-life`, `deprecation`, `mcp`, `ai-agents` and `github-actions`.
