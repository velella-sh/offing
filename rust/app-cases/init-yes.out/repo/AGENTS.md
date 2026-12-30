<!-- offing:begin -->
<!-- This section is maintained by `offing init --agents`. Edit around it, not inside it. -->
## Offing dependency check

Before you add a new package, runtime, or GitHub Action to this project, or pick one to replace another, check it with Ebb.

- Run `npx @velella/ebb check <purl>` with a Package URL, for example `pkg:npm/request@2.88.2`, `pkg:pypi/nose@1.3.7`, or `pkg:github/actions/checkout@v4`. With Ebb's MCP server, call its `check` tool.
- If it reports the package as affected, prefer the replacement it names and tell the user why, citing the evidence links it returns.
- Give the version you intend to use. No data means Ebb has no rule for that package; it is not a claim that the package is safe.
- Do not use this check for security vulnerability audits or for routine upgrades of dependencies the project already uses.
<!-- offing:end -->
