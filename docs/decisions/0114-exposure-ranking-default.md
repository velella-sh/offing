# 0114. List findings by exposure and leave out measured, unused ones by default

Status: Accepted

The [exposure ranking v1](../spec/exposure/v1.md) specification is the contract. The `text`, `markdown`, and `compact` scan formats and the Action's job summary, comment, and scan-mode annotations rank findings by use in code and deadline and leave out `not_affected` ones; `--show-all` and `show-all: true` list everything. `--format vex` is a new format that records every finding and its state.

JSON, SARIF, the other formats, gates, exit codes, and Action outputs keep every finding, so no automation passes that failed before.

One change to `--json` output is not additive. An npm or Python finding no longer carries `usages` and `impact` when usage was not measured: its rule has no usage matchers, or, for npm, the matchers found nothing although code or configuration names the package. The old empty values claimed a measurement that never happened, and would have hidden those findings.
