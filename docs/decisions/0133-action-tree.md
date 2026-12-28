# 0133: Follow the actions that actions use, on request

- Status: accepted
- Date: 2026-12-28
- Issue: [#1841](https://github.com/velella-sh/offing/issues/1841)

## Context

A scan judges only the actions a workflow names. A composite action can use an outdated action, and a JavaScript action can declare a retired runtime. Both show only in the action's own `action.yml`, which is not in the repository.

## Decision

- `offing scan --action-tree` reads `action.yml` from the GitHub API at the commit each reference resolves to. It is off by default, so `scan` stays offline. `GITHUB_TOKEN`, `GH_TOKEN` or `gh auth login` is used when present.
- A file is cached by commit SHA. `--no-cache` downloads it again. The scan cache is off, because a tag can move.
- Nested references get the same action rules, and every fetched action the same Node.js runtime rule. A finding sits on the workflow line, and `dependencyPath` is the chain that brings the action in.
- The walk stops at 10 levels and 200 distinct actions. What it does not follow is listed as unclassified. Any GitHub API error other than a missing file fails the scan.
- The fetching lives outside `src/detectors/`, which stay offline.

## Consequences

- The same commit SHAs give the same result. A tag that moved can change it.
- Local `./` actions, reusable workflows, `docker://` steps and setup inputs inside an action are not followed.
- Only `scan` takes the option: not the Action, the MCP server, `fix` or `explain`.
