# 0131. `scan owner/repo` fetches a public repository

Status: accepted
Date: 2026-12-28

## Context

Trying Offing on a public repository needed a clone first. Scans are otherwise offline.

## Decision

`offing scan <owner>/<repo>` is the one scan form that uses the network, and only when nothing exists at that local
path. It fetches the default branch from github.com with `git` at depth 1, checks out the detector inputs and
`CODEOWNERS`, scans offline, and deletes the copy, also on failure or interruption.

It sends no token and calls no API, so private repositories are out of scope. It runs no hooks or repository code and
does not apply the repository's Offing configuration. The report's `root` is `owner/repo`. Detectors, the engine, MCP
and the Action stay offline.
