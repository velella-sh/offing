---
title: Decision records
description: Index of the architecture, data, contract, and policy decisions behind Offing.
---

# Decision records

These records explain the choices behind Offing's architecture, data format, contracts, and
policy. Each one is accepted unless a later record supersedes it, or unless its status says
otherwise. Records are numbered in the order they were written; this page groups them by theme.

## Detectors

| # | Title | Decision |
| --- | --- | --- |
| [0002](0002-go-ecosystem-support.md) | Add Go as a first-class detector ecosystem | Add evidence-backed Go runtime, toolchain, and direct-module lifecycle detection through the existing detector SDK, without requiring the Go toolchain or network access at scan time. |
| [0007](0007-container-detector.md) | Detect end-of-life container base images from Dockerfiles and Compose files | Add a `container` detector that reports base-image references whose release line has a vendor-published end of life. |
| [0008](0008-kubernetes-detector.md) | Detect removed and deprecated Kubernetes APIs in manifests, Helm charts, and kustomizations | Add a `kubernetes` detector that reports `apiVersion`/`kind` pairs the Kubernetes project has documented as deprecated or no longer served. |
| [0009](0009-java-detector.md) | Detect end-of-support JDK releases and relocated Maven dependencies in JVM projects | Add a `java` detector for pinned or targeted JDKs and Maven coordinates that a vendor or maintainer has documented as out of support or moved. |
| [0011](0011-rust-detector.md) | Detect unsupported Rust toolchains and abandoned or yanked crates | Add a `rust` detector that reads Cargo and toolchain files and reports lifecycle risks an authoritative source states. |
| [0012](0012-dotnet-detector.md) | Detect unsupported .NET targets and deprecated NuGet packages | Add a `dotnet` detector for unsupported .NET SDK/runtime lines and deprecated NuGet packages with publisher evidence. |
| [0013](0013-detector-maturity.md) | Detector maturity levels and the evidence to move between them | Use three levels — `experimental`, `beta`, and `stable` — with fixed evidence floors (fixtures, corpus size, precision, recall) to move between them. |
| [0014](0014-ci-images-detector.md) | Detect retired CI runner images | Add a `ci-images` detector that reports only image lifecycle risks the platform's authoritative documentation explicitly states. |
| [0015](0015-corpus-fetch-strategy.md) | Corpus fetch strategy: sparse checkout, concurrency 16 | Default the public-repository corpus to sparse checkout at concurrency 16, with cache invalidation keyed to detector input declarations. |
| [0123](0123-notebook-scanning.md) | Read notebooks as their own dependency scope | Parse `.ipynb` without executing it; imports declare nothing; the cell is a `jsonPointer`. |

## Data and contracts

| # | Title | Decision |
| --- | --- | --- |
| [0056](0056-fleet-forecast.md) | Record pinned ownership evidence for fleet forecasts | Keep regular fleet reports aggregated, and opt into a pinnable input for offline owner reports, cards and calendars. |
| [0053](0053-agent-drivers.md) | Version the Agent Driver contract | Preserve command migrations, add explicit driver selection and publish a standalone conformance suite. |
| [0004](0004-registry-v2.md) | Key lifecycle rules by PURL and VERS with provenance | Move every ecosystem to one `offing.registry.v2` format keyed by Package URL and VERS, with provenance on each rule. |
| [0005](0005-lifecycle-importers.md) | Draft lifecycle rules with importers; never write the registry | Let importers draft rules from one authoritative source; a person reviews every draft and changes `registry/` in a pull request. |
| [0006](0006-data-bundle.md) | Ship lifecycle data as a versioned, content-addressed bundle | Publish and consume lifecycle data as an `offing.data-bundle.v1` document separate from the code release. |
| [0010](0010-scheduled-end-of-life.md) | Record announced end-of-life dates that have not happened yet | Add a `scheduled-end-of-life` event for announced future ends, reported at low severity and promoted by a reviewed change after the date. |
| [0016](0016-cli-exit-codes.md) | CLI exit codes and error codes | Map failures to five fixed classes and exit codes: policy 1, usage 2, data 3, parse 4, internal 5. |
| [0017](0017-openeox-ingestion.md) | Do not read OpenEoX documents yet; keep CLE as the interchange target | Scans never read OpenEoX; do not ingest it until the Core Schema is final, and keep CLE as the standards interchange path. |
| [0020](0020-data-license.md) | License the lifecycle dataset under CC BY 4.0 | License `registry/` and first-party schemas in the data-only package under CC BY 4.0; keep the rest of the repository Apache-2.0. |
| [0022](0022-python-method-shape.md) | Match Python `TestCase` method calls with a `method` shape | Add a Python-only `method` symbol shape that matches a call by name on any receiver inside a class that directly subclasses `unittest.TestCase` or an alias of it. |
| [0028](0028-mcp-schema-inlining-fails-closed.md) | Publish a self-contained MCP output schema | Inline every cross-file `$ref` before the MCP server advertises a tool's schema and throw when one cannot resolve; same-document references stay, and sibling keywords win over the inlined target. |
| [0032](0032-split-mcp-tools-into-one-file-per-tool.md) | Split the MCP server into one file per tool | Give each MCP tool its own file under `src/mcp/tools/`, list them in a small registry, and prove with a `tools/list` snapshot that no advertised name, description, input schema, output schema, or annotation changed. |
| [0033](0033-required-source-access-date.md) | Require the retrieval date on every lifecycle source | Make `sources[].accessedAt` required in registry v2, backfill every bundled record, and let the importer runner stamp the run date so every finding shows when its source was read. |
| [0049](0049-agent-migrate.md) | Run a scoped local agent migration | Record the resulting local branch and a verification trailer, with measured per-condition benchmark evidence. |
| [0038](0038-forecast-v1-coverage.md) | Add coverage gaps to forecast v1 | Add an optional `noData` field to the CLI and MCP forecast schema. Producers always emit the array. |
| [0051](0051-lifecycle-sbom-properties.md) | Lifecycle metadata in SBOMs | Map dated Ebb rules to versioned CycloneDX properties and SPDX annotations. |
| [0046](0046-sbom-scan.md) | Scan SBOMs through existing report contracts | Feed CLI, Action, and MCP from the same offline scan result, with optional JSON Pointer locations. |
| [0044](0044-schema-contract-ids.md) | Publish stable JSON schema identifiers | Use public Pages URLs and provide a one-release alias map for the former IDs. |
| [0043](0043-config-validation-result.md) | Give config validation a versioned result | Use the bundled schema to report located diagnostics from the CLI and doctor. |
| [0041](0041-forecast-v1-buckets.md) | Add the report's buckets to forecast v1 | Add an optional `buckets` array to the CLI and MCP forecast schema: events by months left, 0-3, 3-6, 6-12, then on to the horizon, each bucket counting every event and listing the ones that affect the repository. One bucket shape serves the terminal report, the document, the first-run summary, and the browser page. |
| [0042](0042-sarif-lifecycle-profile.md) | Publish the lifecycle SARIF profile v1 | Add structured lifecycle details to SARIF rules and results and publish a standalone checker. |
| [0040](0040-mcp-answer-size-and-pointer.md) | Keep MCP tool answers short, and say what is missing | Hold every MCP tool answer under 2,000 estimated tokens by cutting it in place against its own schema, keeping the most severe elements and ending a cut answer with a `more` pointer that counts what is missing and where to read it; `check_dependency` answers with the replacement before the status. |
| [0039](0039-snippet-finding-guidance.md) | Include replacement guidance in snippet findings | Give CLI and MCP snippet findings the flagged code, primary source, and a nullable reviewed replacement. |
| [0097](0097-check-snippet-guard-languages.md) | Use Ebb's Go, Java and C# usage rules in snippet checks | Report source findings through the existing snippet response. |
| [0037](0037-recommend-version-from-bundled-data.md) | Recommend a release line from bundled data only | Add `recommend_version` and `offing recommend`: the newest unended line whose end date is at least 180 days away, from bundled rules only; `no-data` is explicit and never says "latest". |
| [0036](0036-corpus-schema-deno-elixir.md) | Add Deno and Elixir to the public validation schema | Add `deno` and `elixir` to the published corpus ecosystem enum when those detectors gain a public corpus. The change is additive. |
| [0034](0034-detector-limits-in-the-sdk.md) | Publish the detector limits in the SDK | Export `DETECTOR_LIMITS` and its `DetectorLimits` type so the file-size, depth, and vendored-directory bounds are part of the typed detector contract and conformance reads them from there. |
| [0072](0072-browser-forecast-records.md) | Browser forecast records v1 | Share deterministic browser forecast output and the calendar with renderers through a versioned record schema. |
| [0073](https://velella.sh/offing/decisions/0073-predicted-eol-contract/) | Keep predicted end-of-life evidence separate | Give Forecast v1 an optional predictions list and specify separate annotations for lifecycle interchange formats. |
| [0074](https://velella.sh/offing/decisions/0074-configured-test-plans/) | Share configured test plans | Honor the same validated test override in doctor and Autopilot and select a frozen Yarn installation flag. |
| [0079](0079-guarded-autopilot-replay.md) | Guarded Autopilot replay preparation | Run recorded edits inside the isolated preparation path and retain precise refusal reasons. |
| [0080](0080-verified-autopilot-replay.md) | Verify recorded Autopilot migrations locally | Add a pinned-container baseline and verification loop for explicit replay recordings. |
| [0089](0089-ebb-registry-021.md) | Accept Ebb 0.2.1 registry metadata | Accept the new evidence and lifecycle fields within Offing’s v1 reports. |
| [0091](0091-ebb-forecast-predictions.md) | Surface Ebb estimates in forecast horizons | Preserve released confidence labels and render advisory estimates alongside announced dates. |
| [0108](0108-browser-forecast-predictions.md) | Show signed Ebb estimates in the browser forecast | Verify the separate dataset at build time and add optional predictions to the browser’s time buckets. |

## Adoption

| # | Title | Decision |
| --- | --- | --- |
| [0018](0018-adoption-before-v1.md) | Ship v0.8.0 (adoption) and v0.9.0 (visibility) before v1 | Ship adoption then visibility before v1, with usage before attention, and record post-v1 ideas as unscheduled epics. |
| [0019](0019-privacy-first-adoption-metrics.md) | Privacy-first adoption metrics; opt-in telemetry only after v1 | Keep product telemetry off by default forever as the default; any opt-in comes only after a separate post-v1 decision. |
| [0021](0021-one-release-before-v1.md) | Ship adoption and visibility as one release, with one launch | Merge v0.9.0 into v0.8.0 and replace the three mini-launches with one launch that follows the release. |

## Quality

| # | Title | Decision |
| --- | --- | --- |
| [0023](0023-measurable-quality-criteria.md) | Define reference quality as measurable, enforced criteria | **Proposed.** Define eight quality criteria, each enforced by a failing check; zero new debt; existing debt allowlisted with an owner and an expiry of 2027-01-26. |
| [0025](0025-linter-and-formatter.md) | Choose the linter and formatter | Lint with ESLint and typescript-eslint (type-aware); format with Biome; do not use Biome for typed lint or Prettier for format. |
| [0026](0026-public-api-doc-comments.md) | Document the public API and enforce it with lint | Put a behavior-focused doc comment on every public declaration and enforce it with a local ESLint rule; no contract semantics change. |
| [0027](0027-fixtures-invisible-to-scanners.md) | Keep fixtures out of scanners' sight with neutral names | Commit manifest-shaped fixtures under a `.fixture` suffix and restore the real name in a temporary directory at test time; reject archives and dismissals; scanner config is a narrow fallback. |
| [0029](0029-cut-scanner-complexity-by-extracting-the-line-masker.md) | Cut scanner complexity by extracting the line masker and replacing branch chains with tables | Move the per-language literal scanner to `src/usage/masking.ts`, dispatch readers on tables, and prove parity differentially against a build of `main`; the SDK export surface is unchanged. |
| [0030](0030-corpus-selection-and-200-target.md) | Select corpus repositories independently of results; target 200 per ecosystem | Freeze eligibility and stack variety for all 23 buckets before scanning; retain poor results and publish honest shortfalls against 200 reviewed repositories per bucket. Accepted on maintainer merge of the PR for #2116. |

## Operations

| # | Title | Decision |
| --- | --- | --- |
| [0024](0024-ci-lanes.md) | CI lanes: pull request, merge queue, main, nightly, release | **Proposed.** Five CI lanes with wall-clock budgets; one required check (`ci-ok`); the merge queue is the proof that lands on `main`. |

## Policy

| # | Title | Decision |
| --- | --- | --- |
| [0001](0001-typescript-first.md) | TypeScript-first, local-first architecture | Build v0.1 in TypeScript on Node.js 22 or newer, sharing one language across CLI, engine, detectors, Action, and MCP, with no hosted backend. |
| [0003](0003-shared-plugin-packaging.md) | Generate host plugins from shared Offing assets | Keep Skill, runtime, rules, and migration behavior as canonical shared sources and generate Codex and Claude plugins from them so CI fails on drift. |
| [0031](0031-layered-architecture-and-allowed-imports.md) | Layered architecture and the allowed-imports table | **Proposed.** Seven layers (domain, SDK, core, detectors, services, reporters, adapters) with one allowed-imports table and runtime-access rules; each epic #1990 follow-up adds its rule to the checker. |
| [0035](0035-one-error-model-with-stable-codes.md) | One error model with stable reason codes | Every failure carries one reason code that fixes its class and exit code; the CLI error document gains `error.reason` and MCP failures carry the code in `_meta.offing`. |
| [0045](0045-agent-guard-protocol.md) | Agent Guard v1 protocol | Share one lifecycle decision contract across standard I/O, MCP and host hooks while preserving existing responses. |
| [0047](0047-verify-result-contract.md) | Common verification result | Expose one versioned verification document through CLI, MCP, and pull request receipts. |
| [0054](0054-fleet-scan-contract.md) | Fleet scan result | Add pinned repository scan status to the existing aggregate report. |
| [0052](0052-fix-pr-action-evidence.md) | Add evidence and branch ownership checks to fix pull requests | Add opt-in labels, PR outputs, verification evidence, and a lease-guarded bot branch update. |
| [0075](https://velella.sh/offing/decisions/0075-agent-review-action/) | Opt in to inline agent lifecycle reviews | Add optional host-verified attribution and same-repository inline lifecycle reviews with an explicit event. |
| [0048](0048-upgrade-blocker-graph.md) | Upgrade blocker graph | Add evidence-backed dependency chains and deterministic views of confirmed upgrade blockers. |
| [0050](0050-lifecycle-policy-gates.md) | Lifecycle policy gates | Share named, expiring rules across scan interfaces and expose optional violations. |
| [0055](0055-fleet-policy-contract.md) | Fleet policy v1 | Merge organization, team, and repository lifecycle gates with commit-pinned policy sources and line-aware precedence. |
| [0057](0057-container-image-lineage.md) | Container image lineage | Publish exact image ancestry with an offline default and opt-in registry lookups. |
| [0058](0058-lifecycle-attestation.md) | Lifecycle attestation v1 | Bind lifecycle evidence to artifact and Ebb digests and re-evaluate UTC dates independently. |
| [0059](0059-codemod-kit.md) | Codemod v1 kit | Use reviewed code for built-in planners and declarative fixture packs for outside authors. |
| [0060](0060-test-plan-and-run-results.md) | Test plans and test outcomes | Add an offline doctor plan and a versioned record for approved test attempts. |
| [0078](0078-pinned-container-tests.md) | Explicit pinned container tests | Run a reviewed local checkout in the shared Fix Evals sandbox after an explicit test-only request. |
| [0064](0064-autopilot-guardrails-config.md) | Autopilot guardrails configuration | Add optional budgets, path controls, test argv and secret names to config v1. |
| [0066](0066-autopilot-run-state.md) | Autopilot run state | Record phase transitions, the selected migration wave and an optional isolated checkout. |
| [0067](0067-what-if-runtime-simulation.md) | Runtime upgrade simulation | Project proven runtime pins and record static fleet readiness. |
| [0068](0068-campaign-v1.md) | Campaign and campaign state v1 | Select pinned Fleet repositories and exchange campaign plans and state. |
| [0069](0069-stack-context.md) | Stack context at agent session start | Publish bounded reviewed context and preserve existing write hooks. |
| [0070](0070-campaign-board-export.md) | Campaign board export | Project recorded progress into JSON collections and a reproducible site source directory. |
| [0071](0071-proof-bundle-v1.md) | Migration proof v1 | Verify paired scan evidence, local Git path counts, and redacted log digests. |
| [0076](0076-fleet-schema-package-export.md) | Export the fleet v1 schema from npm | Let consumers validate the installed CLI's output against the npm package's version of the schema. |
| [0077](0077-recorded-autopilot-proof.md) | Build proof v1 from a recorded Autopilot run | Publish a local commit range and linked test outcomes with verified, redacted log digests. |
| [0083](0083-resumable-replay.md) | Resume a recorded Autopilot migration | Continue a bounded replay from its recorded local checkout and verify the final wave. |
| [0084](0084-forecast-tool-package.md) | Export the versioned forecast tool module | Provide typed offline input, consented public selectors and packaged forecast records validation. |
| [0085](0085-release-gate-advisory-predictions.md) | Keep release-gate predictions advisory | Preserve confirmed deadlines and no-data enforcement while reporting labeled SBOM estimates as warnings. |
| [0086](0086-forecast-repository-sources.md) | Record consented repository forecast sources | Report parsed and skipped public files and disclose network use on the standalone forecast page. |
| [0087](0087-forecast-runtime-matching.md) | Share runtime matching across forecast inputs | Compare declared-version forecasts on the same supported files and keep standalone project evidence. |
| [0088](0088-campaign-host-publication.md) | Publish approved campaign changes | Checkpoint proof-bound branches and review requests, refresh host evidence and track progress in a private operations issue. |
| [0092](0092-ebb-image-base-os.md) | Report Ebb’s reviewed base operating systems in image lineage | Attach versioned base OS evidence to official image links. |
| [0094](0094-prediction-interchange.md) | Exchange advisory Ebb predictions | Add separately labeled SARIF and SBOM evidence and keep release gates advisory. |
| [0098](0098-check-snippet-runtime-target.md) | Report declared runtime targets in snippet checks | Compare explicit project evidence with Ebb rules while preserving snippet isolation. |
| [0107](0107-policy-and-stack-predictions.md) | Use labeled predictions in policy and stack context | Keep modeled dates distinct and gate them only by explicit confidence. |
| [0109](0109-ebb-sbom-enrichment.md) | Use the Ebb Lifecycle Format for SBOM enrichment | Keep the Offing command and data pins while delegating SBOM output to Ebb. |
| [0110](0110-sarif-code-scanning.md) | Version the SARIF lifecycle consumer contract | Add code scanning severity, stable categories, and external suppressions to SARIF v1. |
| [0111](0111-ebb-input-readers.md) | Read SBOMs and installed lifecycle declarations with Ebb | Add SPDX 3.0 and local OpenEoX inputs, preserve CLE findings and migrate SBOM predictions. |
| [0112](0112-image-scan.md) | Use the scan result for image inventory and lifecycle findings | Add image observations to the existing scan format and keep registry acquisition explicit. |
| [0113](0113-ebb-surface.md) | Retire copied lifecycle data and deprecate duplicate data interfaces | Use Ebb data and rule URLs, keep compatibility wrappers one release, and reject new copied data in CI. |
| [0114](0114-exposure-ranking-default.md) | List findings by exposure by default | Leave measured, unused findings out of human-readable output only, keep gates and machine output complete, and stop claiming unmeasured usage. |
| [0115](0115-organization-dashboard.md) | Organization dashboard | Export versioned dashboard data and a Mizzen site source from one Fleet recording, and record the Ebb data version in it. |
| [0116](0116-guard-fix-hints.md) | Return a fix hint in guard answers | Add optional `suggestedVersion` and `fixCommand` so an agent can apply a reviewed replacement without a person. |
| [0117](0117-upgrade-on-demand.md) | Upgrade on demand | `offing upgrade` and the opt-in `/offing upgrade` comment move a runtime, image or direct npm package to a named version and open a pull request. |
| [0118](0118-image-variant-upgrade.md) | Keep the image variant when upgrading base images | Keep the tag suffix, warn on a distribution change, and judge images in Kubernetes manifests. |
| [0119](0119-safe-auto-merge.md) | Auto-merge only through GitHub, only for verified fix pull requests | Allow list of fixer ids, off by default, gated on a passed receipt and a required check. |
| [0120](0120-merge-confidence-signals.md) | Merge confidence signals on fix pull requests | Age and adoption from Ebb, success rate from reviewed public receipts, no rate below 5. |
| [0121](0121-pull-request-limits.md) | Limit when and how many pull requests open | An optional `pullRequests` block; limits stop opening, never refreshing; ecosystem means detector. |
| [0122](0122-cooldown.md) | Wait before selecting a new release | `cooldown` days in `.offing.json`; a target without an Ebb release date is not selected. |
| [0123](0123-effort-estimate.md) | Estimate the effort of each finding as an hour range | Additive `effort` with low, likely and high hours and reasons in JSON, SARIF, plan and MCP. |
| [0125](0125-monorepo-packages.md) | Count the packages a finding reaches in a monorepo | Additive `packages` and `affectedPackages` from declared workspace files, and `scan --package`. |
| [0126](0126-ebb-official-entry-points.md) | Import Ebb only from its official entry points | The detector SDK re-exports the same guards from `@velella/ebb/registry`. |
| [0127](0127-engines-in-plan.md) | Show the runtime target and upgrade path in `offing plan` | Offing owns both engines; `offing.plan.v1` gains an optional `upgrades` array, built offline. |
| [0128](0128-remove-ebb-duplicates.md) | Remove the interfaces that repeat Ebb's job | `check`, `lookup`, `recommend`, `rules lint`, `check_dependency`, and `recommend_version` are gone; `new-rule` is `new-fixtures`. |
| [0129](0129-first-screen.md) | Put `scan`, `fix` and `guard` on the first screen | Short `--help`; `--help --all` lists everything; `countdown`, `glance`, `status-card`, `timelapse` and `wrapped` are removed. |
| [0130](0130-scan-ci-jobs.md) | Scan output lists CI jobs with their break date | Optional `jobs` array in the scan report; text and HTML draw it as a timeline. |
| [0131](0131-scan-remote-repository.md) | `scan owner/repo` fetches a public repository | The one scan form that uses the network: no token, no repository code, nothing left behind. |
| [0133](0133-self-hosted-labels.md) | Declare self-hosted runner labels | `selfHostedLabels` in `.offing.json`; declared and `self-hosted` jobs get no runner finding. |
| [0134](0134-action-tree.md) | Follow the actions that actions use, on request | `scan --action-tree` reads `action.yml` by commit SHA; scans stay offline without it. |
| [0135](0135-action-settings.md) | Move most Action inputs to `.offing.json` | 19 inputs stay; other settings are keys of the `action` object, and ten inputs are removed. |
| [0136](0136-diff-patch-and-policy-replay.md) | Review patches and replay CI policy through diff | Keep ref comparison compatible and publish versioned patch review, replay and portable CI decisions. |
| [0137](0137-portable-ci-gate.md) | Run the portable CI decision on provider event commits | Reuse the v1 decision across generic CI, GitHub Actions and GitLab CI. |
| [0138](0138-instruction-audit.md) | Report lifecycle evidence in agent instruction files | Share original locations and Ebb evidence without including raw commands or blocks. |
| [0139](0139-answer-check.md) | Report lifecycle evidence in Markdown answers | Check typed blocks and install examples with a shared source map and report per-block coverage. |
| [0140](0140-org-ci-adoption-plan.md) | Stage GitHub CI adoption against immutable repository bases | Pin shared workflows, retain unknown coverage and journal local apply and rollback. |
| [0141](0141-agent-memory.md) | Opt-in local agent memory and the agent event contract | Record hook rejections per project outside the repository and suggest an instruction only while Ebb's verdict is unchanged. |
| [0142](0142-session-report.md) | The session report contract | Count a fix only when a later pass names the rule; share counts and rule IDs, not session identity. |
| [0143](0143-adoption-proposal.md) | Version the files of a single-repository CI adoption proposal | Carry one provenance, state replay absence with a typed reason and clear only Offing's own stale files. |
| [0144](0144-hook-session-outcomes.md) | Hooks record confirmed fixes and session ends | Tie a clean scan to a rejection by path digests kept outside events; event v1 is unchanged. |
| [0145](0145-upgrade-review.md) | Review incomplete upgrades in Git ref diffs | Add advisory occurrence, lockfile and merge-result evidence under `--upgrades`. |
| [0146](0146-actions-lockfile-scan.md) | Actions lockfile facts in scan | Add offline pin coverage and two-ref lockfile changes under `scan --actions-lock`. |
| [0147](0147-incremental-ci-evaluation.md) | Opt-in incremental CI evaluation | Scan only what a change reaches in the Actions graph and fall back to full evaluation otherwise. |
| [0148](0148-upgrade-verification-evidence.md) | Verify migration checks and runtime support coverage | Compare relevant validation and runtime support with separate configuration and observed evidence. |
| [0149](0149-incompatible-version-combinations.md) | Report incompatible version combinations in scan | Add informational `incompatibilities` to `offing.scan.v1`, decided by the Ebb compatibility tables. |
| [0150](0150-os-package-claims.md) | Judge OS packages with Ebb's distribution claims | Packages with their own lifecycle are reported with their own date. |
| [0151](0151-support-declaration.md) | Declare purchased support in .offing.json | `support` entries with an active entitlement move deadlines, and the finding names them. |
| [0152](0152-rust-yaml-fix-edits.md) | Preserve YAML fix bytes with source edits | Apply validated byte ranges to the original buffer and retain template-aware checks. |
| [0153](0153-rust-native-tree-sitter.md) | Use native tree-sitter with UTF-16 output positions | Native queries match the vendored frontend after converting byte offsets. |
| [0154](0154-rust-static-dispatch.md) | Replace computed imports with built-in dispatch | Use static registries and retain driver conformance and fixer replanning. |
| [0155](0155-rust-parser-compatibility.md) | Define compatibility at the parser entry points | Preserve npm version semantics, configure JSON dialects and edit original TOML bytes. |
