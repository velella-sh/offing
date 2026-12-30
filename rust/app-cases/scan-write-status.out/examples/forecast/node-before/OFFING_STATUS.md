# Offing lifecycle status

<!-- Written by `offing scan --write-status`. Do not edit; run it again to refresh. -->

- Findings: 2 (critical 0, high 2, medium 0, low 0, info 0)
- Accepted by baseline: none (no baseline was used)
- Lifecycle data: 0.3.4, evidence reviewed through 2026-12-30 — https://github.com/velella-sh/ebb

## Findings

```text
Offing: 2 findings
npm.package.request.deprecated:package.json:5 package.json:5 high Native fetch or a maintained HTTP client
nodejs.runtime.eol-20:.nvmrc:1 .nvmrc:1 high Node.js 22 LTS or later
```

Details for one finding: `npx @velella/offing explain <finding-id>`. Migration steps: `npx @velella/offing context <finding-id>`. This file is a snapshot, not a substitute for scanning after you edit.
