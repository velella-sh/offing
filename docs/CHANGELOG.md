---
title: Changelog
description: Every Offing release, with a stable link per version.
---

Every release is listed below, newest first. Each heading has a stable anchor, so a link such as [`CHANGELOG.html#v0.1.0`](#v0.1.0) keeps working after later releases. The repository's [CHANGELOG.md](https://github.com/velella-sh/offing/blob/main/CHANGELOG.md) is the source of truth; the [GitHub releases](https://github.com/velella-sh/offing/releases) carry the published notes.

<a id="unreleased"></a>

## Unreleased {#unreleased}

<a id="v0.1.2"></a>

## 0.1.2 - 2026-12-05 {#v0.1.2}

### CLI, MCP, and agent tooling

- Run a short, read-only lifecycle forecast by starting `offing` without a subcommand. Use `offing doctor --tests` to preview project verification commands and `offing config validate` to find configuration errors.
- Check deprecated APIs in Go, Java, and C# source snippets using explicit runtime context. Use the Agent Guard protocol and supported edit or install hooks to check proposed changes.
- Read freshness and lifecycle evidence through the new MCP session context. Run local migration agents against scoped migration packets and inspect the resulting verification receipts.
- Check Gradle and Android declarations, runtime pins in mise, npm `devEngines`, and Python and pip declarations in Conda. Promote the Terraform and database detectors to stable.

### Forecasts, fixes, and fleet

- Forecast repository lifecycle deadlines as text, calendar events, or SVG. Show Ebb predictions as separately labeled estimates with confidence filters. In the browser, open a public GitHub repository with explicit consent or provide local files.
- Run offline upgrade simulations, inspect dependency paths blocking runtime upgrades, and trace container base-image lineage. Apply named lifecycle policy with expiring exceptions and lookahead.
- Preview deterministic fixes for runtime pins and deprecated packages. Develop fixture-driven codemods with `offing codemod test` and validate saved migration receipts independently.
- Preview, replay, and resume bounded Autopilot migrations. Inspect versioned local proof and replay outcomes. The published evaluation fixture uses synthetic evidence.
- Scan pinned repositories with Fleet. Plan and resume campaigns from saved evidence, run approved batches, and export a campaign board. The package now includes the Fleet v1 schema and opt-in campaign workflow template.

### GitHub Action and release evidence

- Use the documented Action v1 inputs and outputs, lifecycle countdowns, and opt-in JSON report uploads. The release tag is `velella-sh/offing@v0.1.2`.
- Review lifecycle findings on changed pull request lines and optionally post verified agent-authored inline reviews or deterministic fix suggestions. Use the scheduled Fix PR workflow for reviewable fixes with artifact-backed receipts.
- Use the manual Autopilot Action template with an explicitly configured driver and bounded execution. Inspect its proof, test results, and budget in the workflow artifacts and summary.
- Scan CycloneDX, SPDX, and Syft SBOMs. Enrich supported CycloneDX and SPDX documents with lifecycle evidence and retain advisory predictions in the SARIF and SBOM output.
- Attest artifact digests with lifecycle evidence. Use the release gate and rollback-readiness checks to evaluate that evidence before deploying or rolling back.
- Validate public JSON schemas and independent conformance tools for rules, agent tooling, codemods, and lifecycle evidence. Read the launch-readiness report for the evidence and status of each launch check.

<a id="v0.1.1"></a>

## 0.1.1 - 2026-11-12 {#v0.1.1}

- Release the Offing package and Action with the post-publish checks fixed to use the `@velella/offing` package name. The package contents are the same as 0.1.0.

<a id="v0.1.0"></a>

## 0.1.0 - 2026-11-11 {#v0.1.0}

- First release of Offing.
