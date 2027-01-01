# Offing Rust migration

Port from `v0.1.9` at `52da4272b3bb7ca75d0ce2c981af70c2c40c07d2`. Start the work packages
after the dependency and scaffold pull requests land. Offing #2165 supplies the 585-case
CLI recording. The TypeScript source is frozen for the port.

Use one isolated worktree, branch and pull request per package. Branch from current
`origin/main` and compare your owned paths to the tag before requesting review. Port
each owned test and fixture with its existing inputs and expected results. Keep outputs,
ordering, error codes, exit codes and file bytes stable. Record any inherited bugs in
the package PR. Follow [AGENTS.md](../AGENTS.md) and leave publication to the maintainer.

`Cargo.toml`, `Cargo.lock`, `lib.rs`, `types.rs` and the differential harness are shared.
A package may refine its own stub signatures and add package-specific adapters and fixtures.
Arrange shared changes in a small prerequisite PR. The approved dependency list starts from
[Ebb #3603](https://github.com/velella-sh/ebb/pull/3603) plus the pinned `velella-ebb` crate.
The earlier plan's YAML, grammar and parser candidates still need parity evidence and dependency review.
Use the existing `network` and `signature-verification` Cargo features in native tests for modules
that implement those boundaries.

## Waves

| Wave | Packages | Agents |
| --- | --- | ---: |
| 1 | [Core](#core), [Settings](#settings) | 2 |
| 2 | [Agent Hooks](#agent-hooks), [Fleet](#fleet), [Infrastructure Detectors](#infra-detectors), [Package Detectors](#package-detectors), [Runtime Detectors](#runtime-detectors), [Specialized Detectors](#special-detectors), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors) | 8 |
| 3 | [Artifacts](#artifacts), [Campaigns](#campaign), [Language Codemods](#codemod-language), [Drift](#drift), [Planning](#planning), [Scan and Reports](#scan), [Setup](#setup), [Upgrade Analysis](#upgrade) | 8 |
| 4 | [GitHub Action](#action), [CI Review](#ci-review), [CLI](#cli), [Runtime Codemods](#codemod-runtime), [Fix](#fix), [MCP and LSP](#servers) | 6 |

The graph has 936 tracked source files, two generated registry modules and 2,917
internal runtime imports. The graph includes value re-exports, literal dynamic imports and the
built-in hook registry's runtime-loaded hosts. The bundled hook resolves to its source entry point.
The driver plugin import resolves outside Offing and the upgrade compatibility import resolves to Ebb.
The `new-detector` command also loads `tools/scaffold/index.ts`, owned by Setup.

The file graph is acyclic. The original, coarser packages introduced cycles when files were
grouped by feature. This schedule assigns individual bridge files to their first consumers.
For example, Core owns `src/fix/kit/define.ts` for both codemod packages and
`src/usage/tree-sitter.ts` for its parser consumers. Only earlier-wave implementations may
be used as prerequisites. The 84 deferred modules below cover 158 imports.
Each affected package gates against injected boundary answers from the module harness. Production
wiring for a deferred import lands after both owners have passed their gates. Retest the original
caller when its target is available. Same-wave seams are wired after that wave; wave-four seams
are wired during final integration.

Line counts include tracked authored sources under `src/`. Vendored tree-sitter artifacts
and the two generated registries have owners and contribute zero lines to sizing. A directory
entry owns every baseline file beneath it. The listed ownership is exhaustive and disjoint.

Regenerate the registry modules with `npm run build`, then use
`node rust/import-graph.mjs` to print the file-level graph or
`node rust/check-plan.mjs` to check ownership, line counts and deferred imports.

Each package runs `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
`cargo test --locked` and `npm run check`. The gates below add package-specific parity.
Use the [shared differential harness](README.md#module-recordings) to test individual
modules or inject answers from the TypeScript baseline. Use the existing application recording
for paths with every real dependency available.

### Risk gates retained from the prior plan

- Core, Source Usage and the codemod owners compare native tree-sitter results on the relevant grammar fixtures.
- Fix proves chosen YAML editing preserves comments, styles and indentation on every affected fixture.
- Core and the relevant detector or codemod owners compare semver, JSONC and TOML parser behavior on existing inputs.
- CLI, Agent Hooks and GitHub Action resolve dynamic entry points explicitly. Exercise the built-in registry
  and test external drivers against the conformance boundary.

## Packages

### core

- **Wave** 1
- **Lines** 5712
- **Owns** `src/baseline.ts` `src/bundled-assets.ts` `src/cache-paths.ts` `src/data-text.ts`
  `src/detectors/container/parse-image.ts` `src/detectors/cpp/parse-vcpkg.ts`
  `src/detectors/github-actions-dotnet.ts` `src/detectors/github-actions-matrix.ts`
  `src/detectors/github-actions-runners.ts` `src/detectors/go/parse-go-mod.ts` `src/detectors/go/parse-go-work.ts`
  `src/detectors/java/jdk-version.ts` `src/detectors/json-lines.ts` `src/detectors/kubernetes/api-version.ts`
  `src/detectors/kubernetes/parse-helm.ts` `src/detectors/npm/manifest.ts` `src/detectors/read-optional.ts`
  `src/detectors/rust/toml-lines.ts` `src/detectors/terraform/parse-version-files.ts` `src/ebb-data.ts`
  `src/engine/resolve.ts` `src/file-system.ts` `src/fix/kit/define.ts` `src/forecast-core.ts`
  `src/forecast-timeline.ts` `src/forecast-version.ts` `src/github-api-values.ts` `src/jsonc.ts`
  `src/lifecycle-event.ts` `src/mermaid.ts` `src/node-file-system.ts` `src/osv-advisories.ts` `src/package-files.ts`
  `src/paid-support.ts` `src/parse-registry.ts` `src/paths.ts` `src/plan-touch-set.ts` `src/reporters/sarif.ts`
  `src/required.ts` `src/rule-finding.ts` `src/rule-resources.ts` `src/runtime-identity.ts` `src/runtime-lines.ts`
  `src/runtime-pin.ts` `src/scan-cache.ts` `src/sdk.ts` `src/source-files.ts` `src/test-runners/files.ts`
  `src/upgrade/python-stdlib.ts` `src/usage-log.ts` `src/usage/tree-sitter.ts` `src/usage/vendor/` `src/verdict.ts`
  `src/verify-result.ts` `src/version-ceiling.ts` `src/version-files/` `src/version.ts` `src/workspaces.ts`
- **Needs** Scaffold and harness.
- **Gate** Replay the shared file, path, parser and lifecycle fixtures. Verify the 0.3.4 data loader in the opt-in build.

### settings

- **Wave** 1
- **Lines** 5565
- **Owns** `src/agent-drivers/result.ts` `src/agent-instructions.ts` `src/agent-pr.ts`
  `src/autopilot/limits/config.ts` `src/autopilot/limits/scope.ts` `src/autopilot/limits/secrets.ts`
  `src/config-action.ts` `src/config.ts` `src/domain.ts` `src/i18n.ts` `src/i18n/` `src/init-hooks.ts`
  `src/init-personal.ts` `src/kube-release.ts` `src/mcp/limit.ts` `src/offing-error.ts` `src/pull-request-limits.ts`
  `src/upgrade/publish.ts` `src/why-red.ts`
- **Needs** Scaffold and harness.
- **Gate** Replay config, limits, locale fallback and error decisions. Compare exact actionable messages.

### agent-hooks

- **Wave** 2
- **Lines** 4855
- **Owns** `src/agent-hooks/bundle.d.ts` `src/agent-hooks/claude-code.ts` `src/agent-hooks/cline.ts`
  `src/agent-hooks/codex.ts` `src/agent-hooks/copilot.ts` `src/agent-hooks/cursor.ts` `src/agent-hooks/devin.ts`
  `src/agent-hooks/gemini.ts` `src/agent-hooks/hosts/` `src/agent-hooks/index.ts` `src/agent-hooks/json-edit.ts`
  `src/agent-hooks/pending-patch.ts` `src/agent-hooks/pre-write.ts` `src/agent-hooks/registry.ts`
  `src/agent-hooks/session-start.ts` `src/agent-hooks/setup-report.ts` `src/agent-hooks/types.ts`
  `src/agent-memory/events.ts` `src/agent-memory/index.ts` `src/agent-memory/pending.ts` `src/agent-memory/replay.ts`
  `src/agent-memory/store.ts` `src/agent-memory/suggestions.ts` `src/answer-check/contracts.ts`
  `src/answer-check/extract.ts` `src/answer-check/report.ts` `src/answer-check/scan.ts`
  `src/answer-check/virtual-path.ts` `src/check-dependency.ts` `src/cli-args.ts` `src/fix-hint.ts`
  `src/guard-parse.ts` `src/guard.ts` `src/init-agents.ts` `src/instruction-audit/` `src/prompt-segment.ts`
  `src/session-report/aggregate.ts` `src/session-report/contracts.ts` `src/session-report/redact.ts`
  `src/session-report/render.ts`
- **Needs** [Core](#core), [Settings](#settings)
- **Gate** Compare per-host hook JSON, refusals, session inputs and settings edits. Exercise built-in host resolution and pending-patch fixtures.

### fleet

- **Wave** 2
- **Lines** 4710
- **Owns** `src/agent-drivers/command.ts` `src/agent-drivers/contract.ts` `src/agent-drivers/index.ts`
  `src/agent-drivers/process.ts` `src/agent-drivers/usage.ts` `src/agent-drivers/vendors.ts` `src/autopilot/state.ts`
  `src/campaign-board/model.ts` `src/campaign/document.ts` `src/campaign/host-git.ts` `src/ci-adoption/files.ts`
  `src/codeowners.ts` `src/commands/internal/remote-scan.ts` `src/cooldown.ts` `src/fleet-forecast/`
  `src/fleet-policy/reference.ts` `src/fleet-policy/remote.ts` `src/fleet/archive.ts` `src/fleet/cache.ts`
  `src/fleet/git.ts` `src/fleet/host.ts` `src/fleet/http.ts` `src/fleet/index.ts` `src/fleet/remote.ts`
  `src/fleet/rollout/contracts.ts` `src/fleet/rollout/inventory.ts` `src/fleet/rollout/plan.ts`
  `src/fleet/rollout/topology.ts` `src/forecast-ics.ts` `src/forecast.ts` `src/proof/` `src/receipt.ts`
  `src/reporters/shared.ts`
- **Needs** [Core](#core), [Settings](#settings)
- **Gate** Replay fleet inputs, ordering, forecasts, receipts and test-runner I/O using local fixtures or recorded host replies.

### infra-detectors

- **Wave** 2
- **Lines** 5527
- **Owns** `src/detectors/ci-images/parse-azure-pipelines.ts` `src/detectors/ci-images/parse-circleci.ts`
  `src/detectors/ci-images/parse-gitlab-ci.ts` `src/detectors/ci-images/parse-jenkinsfile.ts`
  `src/detectors/ci-images/parse-yaml-ci.ts` `src/detectors/ci-images/reference.ts`
  `src/detectors/database/parse-terraform.ts` `src/detectors/kubernetes/helm-charts.ts`
  `src/detectors/kubernetes/index.ts` `src/detectors/kubernetes/parse-kustomize.ts`
  `src/detectors/kubernetes/parse-manifest.ts` `src/detectors/kubernetes/parse-releases.ts`
  `src/detectors/nix-bazel.ts` `src/detectors/nix-bazel/parse.ts` `src/detectors/serverless/` `src/detectors/shell/`
  `src/detectors/terraform/hcl.ts` `src/detectors/terraform/index.ts` `src/detectors/terraform/kubernetes.ts`
  `src/detectors/terraform/parse-lock.ts` `src/detectors/terraform/parse-terraform.ts`
  `src/detectors/terraform/plan.ts`
- **Needs** [Core](#core)
- **Gate** Replay infrastructure detector fixtures and compare locations, findings, coverage and unclassified cases. Package coverage boundary and integration handoff: [module-cases/infra-coverage.md](module-cases/infra-coverage.md).

### package-detectors

- **Wave** 2
- **Lines** 5248
- **Owns** `src/detectors/deno/` `src/detectors/go/index.ts` `src/detectors/npm/dependency-graph.ts`
  `src/detectors/npm/dev-engines.ts` `src/detectors/npm/index.ts` `src/detectors/npm/lockfiles/`
  `src/detectors/npm/project.ts` `src/detectors/npm/rules.ts` `src/detectors/npm/runtime-rules.ts`
  `src/detectors/npm/runtime.ts` `src/detectors/npm/scripts.ts` `src/detectors/npm/specifiers.ts`
  `src/detectors/php/` `src/detectors/python/` `src/detectors/rust/index.ts` `src/detectors/rust/parse-cargo-lock.ts`
  `src/detectors/rust/parse-cargo-toml.ts` `src/detectors/rust/parse-rust-toolchain.ts`
  `src/upgrade/composer-lock.ts` `src/upgrade/lock-graph.ts` `src/usage/mentions.ts`
- **Needs** [Core](#core)
- **Gate** Replay manifest and lockfile fixtures and compare package locations, findings and dependency paths.

### runtime-detectors

- **Wave** 2
- **Lines** 4071
- **Owns** `src/detectors/android/` `src/detectors/dotnet/` `src/detectors/java/index.ts`
  `src/detectors/java/parse-catalog.ts` `src/detectors/java/parse-gradle.ts` `src/detectors/java/parse-pins.ts`
  `src/detectors/java/parse-pom.ts` `src/detectors/java/parse-wrapper.ts` `src/detectors/java/xml.ts`
  `src/detectors/ruby/index.ts` `src/detectors/ruby/parse-gemfile-lock.ts` `src/detectors/ruby/parse-gemfile.ts`
  `src/detectors/ruby/parse-ruby-requirement.ts` `src/detectors/ruby/parse-ruby-runtime.ts` `src/detectors/scala/`
- **Needs** [Core](#core)
- **Gate** Replay runtime declarations across owned ecosystems and compare file, line, input and evidence data.

### special-detectors

- **Wave** 2
- **Lines** 4179
- **Owns** `src/detectors/browser-extensions.ts` `src/detectors/browser-extensions/parse.ts`
  `src/detectors/cpp/index.ts` `src/detectors/cpp/parse-cmakelists.ts` `src/detectors/cpp/parse-conan.ts`
  `src/detectors/dart/` `src/detectors/declaration-detector.ts` `src/detectors/elixir/` `src/detectors/game-engines/`
  `src/detectors/more-languages.ts` `src/detectors/more-languages/parse.ts` `src/detectors/swift/`
  `src/upgrade/dart-sdk.ts`
- **Needs** [Core](#core)
- **Gate** Replay the owned language and platform detector fixtures, preserving input attribution and source positions.

### usage

- **Wave** 2
- **Lines** 5979
- **Owns** `src/cle-ingest.ts` `src/conformance/checks/bounds.ts` `src/conformance/index.ts` `src/detector-inputs.ts`
  `src/diff.ts` `src/engine/detect.ts` `src/engine/discover.ts` `src/engine/index.ts` `src/engine/report.ts`
  `src/kube-target.ts` `src/self-hosted-labels.ts` `src/source-usage.ts` `src/usage/binding-budget.ts`
  `src/usage/call-matching.ts` `src/usage/checkout.ts` `src/usage/config-keys.ts` `src/usage/csharp.ts`
  `src/usage/dart.ts` `src/usage/dynamic-references.ts` `src/usage/file-scan.ts` `src/usage/go.ts`
  `src/usage/guard-symbols.ts` `src/usage/impact.ts` `src/usage/import-readers.ts` `src/usage/imports.ts`
  `src/usage/java.ts` `src/usage/javascript-imports.ts` `src/usage/javascript.ts` `src/usage/masking.ts`
  `src/usage/memory-guard.ts` `src/usage/module-matches.ts` `src/usage/parsers.ts` `src/usage/patterns.ts`
  `src/usage/php.ts` `src/usage/python.ts` `src/usage/queries/` `src/usage/ruby-invocations.ts` `src/usage/ruby.ts`
  `src/usage/rust.ts` `src/usage/symbols.ts` `src/usage/usage-results.ts`
- **Needs** [Core](#core), [Settings](#settings)
- **Gate** Compare owned usage and scan-engine fixtures including non-ASCII, query grammar parity and deterministic detector ordering.

### workflow-detectors

- **Wave** 2
- **Lines** 5023
- **Owns** `src/action-tree.ts` `src/detectors/container/image-lifecycle.ts` `src/detectors/container/os-packages.ts`
  `src/detectors/container/package-claims.ts` `src/detectors/container/package-database.ts`
  `src/detectors/container/parse-compose.ts` `src/detectors/container/parse-devcontainer.ts`
  `src/detectors/container/parse-dockerfile.ts` `src/detectors/container/parse-manifest.ts`
  `src/detectors/container/rootfs.ts` `src/detectors/container/rpmdb.ts` `src/detectors/database/parse-compose.ts`
  `src/detectors/github-actions-images.ts` `src/detectors/github-actions-local.ts`
  `src/detectors/github-actions-node.ts` `src/detectors/github-actions-reference.ts`
  `src/detectors/github-actions-run-commands.ts` `src/detectors/github-actions-run-steps.ts`
  `src/detectors/github-actions-runtime.ts` `src/detectors/github-actions-setup.ts`
  `src/detectors/github-actions-workflow-commands.ts` `src/detectors/github-actions.ts` `src/job-deadlines.ts`
  `src/lineage/`
- **Needs** [Core](#core), [Settings](#settings)
- **Gate** Replay workflow, recipe and container fixtures including matrices, runner versions, lineage and local action paths.

### artifacts

- **Wave** 3
- **Lines** 4352
- **Owns** `src/check-dependency-types.ts` `src/check-snippet.ts` `src/cli-artifact-scan.ts`
  `src/compat-check/evaluate.ts` `src/drift/command.ts` `src/drift/production-claims.ts` `src/image-scan/`
  `src/infra-compat/` `src/inventory/` `src/sbom-scan.ts` `src/sbom/input.ts` `src/sbom/lifecycle.ts`
  `src/snippet-runtime.ts` `src/snippet-symbols.ts` `src/upgrade/direct.ts`
- **Needs** [Agent Hooks](#agent-hooks), [Core](#core), [Fleet](#fleet), [Infrastructure Detectors](#infra-detectors), [Package Detectors](#package-detectors), [Runtime Detectors](#runtime-detectors), [Settings](#settings), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Replay SBOM and image ingestion, inventory, dependency checks and snippets. Validate emitted schemas.

### campaign

- **Wave** 3
- **Lines** 5370
- **Owns** `src/action-tracking-issue.ts` `src/actions-rescue.ts` `src/agent-drivers/replay.ts`
  `src/autopilot/limits/budget.ts` `src/autopilot/plan.ts` `src/autopilot/replay.ts` `src/autopilot/test-command.ts`
  `src/autopilot/worktree.ts` `src/campaign/forge.ts` `src/campaign/host-config.ts` `src/campaign/host-http.ts`
  `src/campaign/proof.ts` `src/campaign/publication.ts` `src/campaign/run.ts` `src/campaign/tracking.ts`
  `src/github-action/autopilot-evidence.ts` `src/policy-replay/cache.ts` `src/policy-replay/contracts.ts`
  `src/policy-replay/history.ts` `src/policy-replay/remote.ts` `src/policy-replay/report.ts`
  `src/policy-replay/run.ts` `src/runtime-upgrade-pr.ts` `src/treemap.ts` `src/watch-board.ts` `src/watch.ts`
- **Needs** [Core](#core), [Fleet](#fleet), [Settings](#settings), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Replay campaign, board, autopilot and policy-replay cases. Compare persisted state and proof references.

### codemod-language

- **Wave** 3
- **Lines** 4314
- **Owns** `src/fix/codemods/dockerfile-legacy.ts` `src/fix/codemods/node-buffer.ts`
  `src/fix/codemods/node-renames.ts` `src/fix/codemods/packages/` `src/fix/codemods/php-8.ts`
  `src/fix/codemods/python-imp.ts` `src/fix/codemods/python-renames.ts` `src/fix/codemods/python-utcnow.ts`
  `src/fix/codemods/shared/`
- **Needs** [Core](#core), [Infrastructure Detectors](#infra-detectors), [Package Detectors](#package-detectors), [Settings](#settings), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Replay the owned source rewrites byte for byte, including refusals, no-ops, CRLF and non-ASCII input.

### drift

- **Wave** 3
- **Lines** 5919
- **Owns** `src/compat-check/facts.ts` `src/detectors/ruby/parse-gemspec.ts` `src/drift/dockerfile-arg.ts`
  `src/drift/dotnet.ts` `src/drift/elixir.ts` `src/drift/go.ts` `src/drift/index.ts` `src/drift/java.ts`
  `src/drift/nodejs.ts` `src/drift/php.ts` `src/drift/python.ts` `src/drift/ruby.ts` `src/drift/rust.ts`
  `src/drift/terraform.ts` `src/drift/types.ts`
- **Needs** [Core](#core), [Infrastructure Detectors](#infra-detectors), [Package Detectors](#package-detectors), [Runtime Detectors](#runtime-detectors), [Specialized Detectors](#special-detectors), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Replay announced and production drift from each runtime and preserve evidence order and source locations.

### planning

- **Wave** 3
- **Lines** 4527
- **Owns** `src/actions-lockfile/edges.ts` `src/actions-lockfile/reader.ts` `src/actions-lockfile/resolve.ts`
  `src/attestation/check.ts` `src/attestation/statement.ts` `src/commands/internal/fleet-forecast.ts`
  `src/forecast-tool-types.ts` `src/forecast-tool.ts` `src/forecast-tool/` `src/org-dashboard/model.ts`
  `src/patch-review/` `src/plan-build.ts` `src/plan-waves.ts` `src/plan.ts` `src/predicted/`
  `src/receipt-markdown.ts` `src/recommend.ts` `src/release-gate/attestation.ts` `src/release-gate/prediction.ts`
  `src/release-gate/render.ts` `src/rollup.ts` `src/upgrade-completeness/actions.ts`
  `src/upgrade-completeness/providers/runtimes.ts` `src/upgrade-completeness/review.ts`
  `src/upgrade-completeness/runtimes.ts` `src/upgrade-completeness/scope.ts` `src/what-if/fleet.ts`
  `src/workflow-version-consistency/collect.ts` `src/workflow-version-consistency/compare.ts`
- **Needs** [Core](#core), [Fleet](#fleet), [Package Detectors](#package-detectors), [Runtime Detectors](#runtime-detectors), [Settings](#settings), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Replay upgrade plans, graph ordering, what-if, release gates, receipts and forecast cases.

### scan

- **Wave** 3
- **Lines** 5980
- **Owns** `src/action-auto-merge.ts` `src/agent-hooks/command.ts` `src/ci-gate/options.ts` `src/ci-gate/snapshot.ts`
  `src/ci-map.ts` `src/commands/policy.ts` `src/compat-check/render.ts` `src/detectors/ci-images/index.ts`
  `src/detectors/container/index.ts` `src/detectors/database/index.ts` `src/detectors/game-engines.ts`
  `src/detectors/index.ts` `src/effort.ts` `src/exposure.ts` `src/fleet-policy/cache.ts`
  `src/fleet-policy/compliance.ts` `src/fleet-policy/document.ts` `src/fleet-policy/load.ts`
  `src/fleet-policy/merge.ts` `src/forecast-svg.ts` `src/github-action/diff.ts` `src/merge-confidence.ts`
  `src/monorepo.ts` `src/plan-render.ts` `src/policy.ts` `src/public-receipts.ts` `src/release-gate/decision.ts`
  `src/release-manifest.ts` `src/reporters.ts` `src/reporters/chat.ts` `src/reporters/codequality.ts`
  `src/reporters/compact.ts` `src/reporters/html.ts` `src/reporters/json.ts` `src/reporters/junit.ts`
  `src/reporters/markdown.ts` `src/reporters/rdjson.ts` `src/reporters/registry.ts` `src/reporters/text.ts`
  `src/reporters/webhook.ts` `src/sbom/vex.ts` `src/scan-builtins.ts` `src/scan-selectors.ts` `src/status-file.ts`
  `src/tui.ts` `src/verify-release.ts` `src/what-if/render.ts`
- **Needs** [Agent Hooks](#agent-hooks), [Core](#core), [Fleet](#fleet), [Infrastructure Detectors](#infra-detectors), [Package Detectors](#package-detectors), [Runtime Detectors](#runtime-detectors), [Settings](#settings), [Specialized Detectors](#special-detectors), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Replay scan aggregation and every owned report format. Check report schemas, ordering and written files.

### setup

- **Wave** 3
- **Lines** 4727
- **Owns** `src/agent-guard-request.ts` `src/agent-memory/init-handlers.ts` `src/badge.ts`
  `src/ci-adoption/workflow.ts` `src/ci-templates.ts` `src/commands/completions.ts` `src/commands/config.ts`
  `src/commands/dependabot-config.ts` `src/commands/doctor.ts` `src/commands/init.ts`
  `src/commands/internal/failure.ts` `src/commands/internal/guard-protocol.ts`
  `src/commands/internal/value-options.ts` `src/commands/new-detector.ts` `src/commands/new-fixtures.ts`
  `src/commands/report-issue.ts` `src/commands/runtime.ts` `src/commands/setup.ts` `src/commands/types.ts`
  `src/config-validate.ts` `src/dependabot-config.ts` `src/doctor.ts` `src/errors.ts` `src/fixture-names.ts`
  `src/init.ts` `src/onboarding.ts` `src/renovate-preset.ts` `src/report-issue.ts` `src/setup.ts`
- **Needs** [Agent Hooks](#agent-hooks), [Core](#core), [Fleet](#fleet), [Settings](#settings), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Replay init, doctor, setup and scaffold cases. Compare written files, completions and reported exit codes.
- Also owns the CLI scaffolder under `tools/scaffold/`.

### upgrade

- **Wave** 3
- **Lines** 5890
- **Owns** `src/campaign/select.ts` `src/upgrade/command.ts` `src/upgrade/engine-util.ts` `src/upgrade/go-modules.ts`
  `src/upgrade/graph.ts` `src/upgrade/index.ts` `src/upgrade/manifest-paths.ts` `src/upgrade/node-apis.ts`
  `src/upgrade/npm-lock.ts` `src/upgrade/npm-paths.ts` `src/upgrade/paths-domains.ts` `src/upgrade/paths-search.ts`
  `src/upgrade/paths-support.ts` `src/upgrade/paths-types.ts` `src/upgrade/pep440.ts` `src/upgrade/pnpm-lock.ts`
  `src/upgrade/poetry-lock.ts` `src/upgrade/render-graph.ts` `src/upgrade/support-components.ts`
  `src/upgrade/support-optimizer.ts` `src/upgrade/support-prune.ts` `src/upgrade/support-report.ts`
  `src/upgrade/support-rows.ts` `src/upgrade/support-search.ts` `src/upgrade/support-types.ts`
  `src/upgrade/support-windows.ts` `src/upgrade/target-lifecycle.ts` `src/upgrade/types.ts`
  `src/upgrade/upgrade-paths.ts` `src/upgrade/uv-pdm-lock.ts` `src/what-if/effort.ts` `src/what-if/forecast.ts`
  `src/what-if/index.ts` `src/what-if/pins.ts` `src/what-if/target.ts`
- **Needs** [Core](#core), [Fleet](#fleet), [Package Detectors](#package-detectors), [Runtime Detectors](#runtime-detectors), [Settings](#settings), [Specialized Detectors](#special-detectors), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Replay lock graphs, support windows and recommended upgrade paths with deterministic ordering.

### action

- **Wave** 4
- **Lines** 5924
- **Owns** `src/action-agent-review-details.ts` `src/action-agent-review-fork-origin.ts`
  `src/action-agent-review-fork.ts` `src/action-agent-review-store.ts` `src/action-agent-review.ts`
  `src/action-autopilot.ts` `src/action-commands.ts` `src/action-fix-pr.ts` `src/action-io.ts` `src/action-rescue.ts`
  `src/action-upgrade.ts` `src/action.ts` `src/fix-pr-body.ts` `src/forge.ts` `src/github-action.ts`
  `src/github-action/agent-authors.ts` `src/github-action/autopilot-inputs.ts`
  `src/github-action/autopilot-tracking.ts` `src/github-action/forecast.ts` `src/github-action/fork-snapshot.ts`
  `src/github-action/inputs.ts` `src/github-action/onboarding.ts` `src/github-action/outputs.ts`
  `src/github-action/pr-context.ts` `src/github-action/pr-countdown.ts` `src/github-action/release-gate.ts`
  `src/github-action/render.ts` `src/github-action/review.ts` `src/github-action/run.ts` `src/github-action/scan.ts`
  `src/github-action/types.ts` `src/pr-comment.ts`
- **Needs** [Artifacts](#artifacts), [Campaigns](#campaign), [Core](#core), [Fleet](#fleet), [Package Detectors](#package-detectors), [Planning](#planning), [Scan and Reports](#scan), [Settings](#settings), [Setup](#setup), [Source Usage](#usage)
- **Gate** Replay action inputs, outputs, artifacts and PR comments against recorded GitHub replies. Keep token scopes unchanged.

### ci-review

- **Wave** 4
- **Lines** 4851
- **Owns** `src/actions-lockfile/compare.ts` `src/actions-lockfile/scan-adapter.ts`
  `src/actions-lockfile/scan-cli.ts` `src/adoption-kit/` `src/ci-adoption/contracts.ts` `src/ci-adoption/discover.ts`
  `src/ci-adoption/index.ts` `src/ci-adoption/step.ts` `src/ci-gate/cli.ts` `src/ci-gate/context.ts`
  `src/ci-gate/contracts.ts` `src/ci-gate/evaluate.ts` `src/ci-gate/evidence.ts` `src/ci-gate/github.ts`
  `src/ci-gate/gitlab.ts` `src/ci-gate/index.ts` `src/ci-gate/refs.ts` `src/ci-gate/render.ts` `src/ci-gate/scan.ts`
  `src/ci-incremental-review/` `src/commands/diff.ts` `src/commands/internal/adoption.ts`
  `src/commands/internal/fleet-adoption.ts` `src/commands/scan.ts` `src/dependency-bot-companion/`
  `src/fleet/rollout/apply.ts` `src/fleet/rollout/index.ts` `src/fleet/rollout/journal.ts`
  `src/fleet/rollout/template.ts` `src/github-action/ci.ts` `src/merge-result-review/`
  `src/migration-evidence-review/` `src/policy-replay/index.ts` `src/policy-replay/scan.ts`
  `src/required-check-readiness/` `src/support-matrix-verification/`
  `src/upgrade-completeness/providers/verification.ts` `src/upgrade-completeness/render.ts`
  `src/workflow-version-consistency/evidence.ts`
- **Needs** [Agent Hooks](#agent-hooks), [Campaigns](#campaign), [Core](#core), [Fleet](#fleet), [Planning](#planning), [Scan and Reports](#scan), [Settings](#settings), [Setup](#setup), [Upgrade Analysis](#upgrade), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Replay CI gates, adoption, workflow locks and merge evidence against GitHub and GitLab fixtures.

### cli

- **Wave** 4
- **Lines** 4824
- **Owns** `src/answer-check/index.ts` `src/attestation/build.ts` `src/campaign-board/export.ts` `src/cli-main.ts`
  `src/cli.ts` `src/commands/attest.ts` `src/commands/autopilot.ts` `src/commands/badge.ts`
  `src/commands/baseline.ts` `src/commands/campaign-board.ts` `src/commands/campaign.ts`
  `src/commands/capabilities.ts` `src/commands/check-snippet.ts` `src/commands/context.ts` `src/commands/data.ts`
  `src/commands/drift.ts` `src/commands/drivers.ts` `src/commands/explain.ts` `src/commands/export.ts`
  `src/commands/fleet.ts` `src/commands/forecast.ts` `src/commands/guard.ts` `src/commands/hook.ts`
  `src/commands/index.generated.ts` `src/commands/internal/action-tree.ts` `src/commands/internal/scan-policy.ts`
  `src/commands/internal/unknown-flags.ts` `src/commands/internal/what-if.ts` `src/commands/inventory.ts`
  `src/commands/lineage.ts` `src/commands/org-dashboard.ts` `src/commands/plan.ts` `src/commands/prompt.ts`
  `src/commands/proof.ts` `src/commands/receipt.ts` `src/commands/release-gate.ts` `src/commands/renovate-preset.ts`
  `src/commands/rollback-readiness.ts` `src/commands/rollup.ts` `src/commands/rules.ts` `src/commands/sbom.ts`
  `src/commands/upgrade-check.ts` `src/commands/upgrade.ts` `src/commands/usage.ts` `src/commands/verify.ts`
  `src/commands/watch.ts` `src/completions.ts` `src/demo.ts` `src/export/portal.ts` `src/fleet/pins.ts`
  `src/onboarding/first-run.ts` `src/org-dashboard/export.ts` `src/plan-upgrade.ts` `src/release-gate/inputs.ts`
  `src/rule-test.ts` `src/sbom/enrich.ts` `src/session-report/index.ts`
- **Needs** [Agent Hooks](#agent-hooks), [Artifacts](#artifacts), [Campaigns](#campaign), [Core](#core), [Fleet](#fleet), [Planning](#planning), [Scan and Reports](#scan), [Settings](#settings), [Setup](#setup), [Upgrade Analysis](#upgrade), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Compare command routing, flag errors, status codes and stdout/stderr with the module harness. Run the full CLI replay at integration.

### codemod-runtime

- **Wave** 4
- **Lines** 4096
- **Owns** `src/commands/codemod.ts` `src/commands/migrate.ts` `src/fix/codemods/action-runtime.ts`
  `src/fix/codemods/index.ts` `src/fix/codemods/javax-jakarta.ts` `src/fix/codemods/k8s-ingress-v1.ts`
  `src/fix/codemods/node-util-is.ts` `src/fix/codemods/terraform-legacy.ts` `src/fix/codemods/workflow-commands.ts`
  `src/fix/registry.generated.ts` `src/migrate/` `src/migration-packet.ts` `src/migration-prompt.ts`
  `src/test-runners/consumer.ts` `src/test-runners/detect.ts` `src/test-runners/docker.ts`
  `src/test-runners/junit.ts` `src/test-runners/profiles.ts` `src/test-runners/run.ts`
- **Needs** [Campaigns](#campaign), [Language Codemods](#codemod-language), [Core](#core), [Fleet](#fleet), [Infrastructure Detectors](#infra-detectors), [Runtime Detectors](#runtime-detectors), [Scan and Reports](#scan), [Settings](#settings), [Setup](#setup), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Replay owned rewrites and migration issues byte for byte. Preserve comments, indentation and failure atomicity. Generate a complete codemod registry from the ported definitions.

### fix

- **Wave** 4
- **Lines** 4815
- **Owns** `src/commands/fix.ts` `src/fix-outcome-verification/` `src/fix-show.ts` `src/fix/action-inputs.ts`
  `src/fix/dockerfile.ts` `src/fix/git.ts` `src/fix/github-actions.ts` `src/fix/go-mod.ts` `src/fix/helm-chart.ts`
  `src/fix/index.ts` `src/fix/java.ts` `src/fix/kit/conformance.ts` `src/fix/kit/declaration.ts`
  `src/fix/kit/fixture.ts` `src/fix/kit/guarded.ts` `src/fix/kit/network-guard.ts` `src/fix/kit/worker.ts`
  `src/fix/kubernetes.ts` `src/fix/python.ts` `src/fix/render-patches.ts` `src/fix/runtime-pins.ts`
  `src/fix/runtime-upgrade.ts` `src/fix/transitive.ts` `src/fix/types.ts` `src/fix/verify.ts`
- **Needs** [Campaigns](#campaign), [Language Codemods](#codemod-language), [Core](#core), [Drift](#drift), [Fleet](#fleet), [Infrastructure Detectors](#infra-detectors), [Package Detectors](#package-detectors), [Planning](#planning), [Runtime Detectors](#runtime-detectors), [Scan and Reports](#scan), [Settings](#settings), [Setup](#setup), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Compare plans, refusals, patches, previews, applied working trees and atomic failure. Drive the planner with an injected registry until the production registry is available.

### servers

- **Wave** 4
- **Lines** 4074
- **Owns** `src/agent-guard.ts` `src/agent-tools.ts` `src/capabilities.ts` `src/capabilities/` `src/commands/lsp.ts`
  `src/commands/mcp.ts` `src/conformance/checks/determinism.ts` `src/conformance/checks/evidence.ts`
  `src/conformance/checks/inputs.ts` `src/conformance/checks/locations.ts` `src/conformance/checks/malformed.ts`
  `src/conformance/checks/zero.ts` `src/conformance/trace-reads.ts` `src/drift/production.ts` `src/index.ts`
  `src/lsp.ts` `src/lsp/` `src/mcp-http.ts` `src/mcp-server.ts` `src/mcp.ts` `src/mcp/output-schema.ts`
  `src/mcp/registry.ts` `src/mcp/tool-names.ts` `src/mcp/tool-support.ts` `src/mcp/tools/` `src/scan-request.ts`
  `src/stack-context-local.ts` `src/stack-context.ts`
- **Needs** [Agent Hooks](#agent-hooks), [Artifacts](#artifacts), [Core](#core), [Drift](#drift), [Fleet](#fleet), [Planning](#planning), [Scan and Reports](#scan), [Settings](#settings), [Setup](#setup), [Upgrade Analysis](#upgrade), [Source Usage](#usage), [Workflow and Container Detectors](#workflow-detectors)
- **Gate** Replay all recorded MCP and LSP sessions with exact IDs, errors and framing. Port unrecorded unit fixtures too.

## Deferred runtime imports

Each row names the stub module and every caller that may use its recorded boundary answers.
The plan checker compares the table to the baseline graph. Keep it as a baseline record
and track completed production wiring in the owning PRs.

| Stub module | Target wave | Callers |
| --- | ---: | --- |
| `src/action-fix-pr.ts` | 4 | `src/actions-rescue.ts`, `src/upgrade/publish.ts` |
| `src/action-io.ts` | 4 | `src/github-action/ci.ts` |
| `src/agent-guard.ts` | 4 | `src/agent-hooks/command.ts`, `src/agent-hooks/pre-write.ts`, `src/commands/internal/guard-protocol.ts`, `src/guard.ts` |
| `src/campaign/select.ts` | 3 | `src/fleet/index.ts` |
| `src/capabilities.ts` | 4 | `src/commands/capabilities.ts` |
| `src/check-dependency-types.ts` | 3 | `src/check-dependency.ts` |
| `src/check-snippet.ts` | 3 | `src/agent-hooks/pre-write.ts`, `src/answer-check/scan.ts`, `src/instruction-audit/index.ts` |
| `src/cli-artifact-scan.ts` | 3 | `src/commands/runtime.ts` |
| `src/commands/codemod.ts` | 4 | `src/commands/index.generated.ts` |
| `src/commands/diff.ts` | 4 | `src/commands/index.generated.ts` |
| `src/commands/fix.ts` | 4 | `src/commands/index.generated.ts` |
| `src/commands/internal/action-tree.ts` | 4 | `src/commands/runtime.ts` |
| `src/commands/internal/adoption.ts` | 4 | `src/commands/init.ts`, `src/commands/setup.ts` |
| `src/commands/internal/fleet-adoption.ts` | 4 | `src/commands/fleet.ts` |
| `src/commands/internal/scan-policy.ts` | 4 | `src/commands/runtime.ts` |
| `src/commands/lsp.ts` | 4 | `src/commands/index.generated.ts` |
| `src/commands/mcp.ts` | 4 | `src/commands/index.generated.ts` |
| `src/commands/migrate.ts` | 4 | `src/commands/index.generated.ts` |
| `src/commands/scan.ts` | 4 | `src/commands/index.generated.ts` |
| `src/compat-check/facts.ts` | 3 | `src/compat-check/evaluate.ts`, `src/infra-compat/gpu.ts`, `src/infra-compat/kubernetes.ts` |
| `src/demo.ts` | 4 | `src/commands/runtime.ts` |
| `src/detector-inputs.ts` | 2 | `src/fleet/index.ts` |
| `src/detectors/container/image-lifecycle.ts` | 2 | `src/fleet/index.ts` |
| `src/detectors/index.ts` | 3 | `src/actions-rescue.ts`, `src/autopilot/plan.ts`, `src/check-snippet.ts`, `src/commands/dependabot-config.ts`, `src/commands/runtime.ts`, `src/fleet/index.ts` |
| `src/detectors/python/shared.ts` | 2 | `src/guard-parse.ts` |
| `src/domain.ts` | 1 | `src/sdk.ts` |
| `src/drift/index.ts` | 3 | `src/drift/command.ts`, `src/predicted/forecast.ts`, `src/upgrade/direct.ts` |
| `src/drift/production.ts` | 4 | `src/drift/command.ts` |
| `src/effort.ts` | 3 | `src/commands/runtime.ts`, `src/plan-build.ts` |
| `src/fix-outcome-verification/render.ts` | 4 | `src/dependency-bot-companion/patch.ts` |
| `src/fix-outcome-verification/targets.ts` | 4 | `src/dependency-bot-companion/patch.ts` |
| `src/fix-outcome-verification/verify.ts` | 4 | `src/dependency-bot-companion/patch.ts` |
| `src/fix/action-inputs.ts` | 4 | `src/action-fix-pr.ts`, `src/action-tree.ts`, `src/actions-rescue.ts` |
| `src/fix/dockerfile.ts` | 4 | `src/fix/registry.generated.ts`, `src/upgrade/direct.ts` |
| `src/fix/git.ts` | 4 | `src/action-autopilot.ts`, `src/action-fix-pr.ts`, `src/autopilot/worktree.ts`, `src/commands/upgrade.ts`, `src/github-action/autopilot-evidence.ts`, `src/upgrade/publish.ts` |
| `src/fix/github-actions.ts` | 4 | `src/action-auto-merge.ts`, `src/dependency-bot-companion/patch.ts`, `src/fix/registry.generated.ts` |
| `src/fix/go-mod.ts` | 4 | `src/fix/registry.generated.ts` |
| `src/fix/index.ts` | 4 | `src/action-agent-review-details.ts`, `src/action-auto-merge.ts`, `src/action-fix-pr.ts`, `src/autopilot/plan.ts`, `src/autopilot/worktree.ts`, `src/campaign/select.ts`, `src/ci-gate/evidence.ts`, `src/dependency-bot-companion/patch.ts`, `src/github-action/diff.ts`, `src/migrate/index.ts`, `src/patch-review/index.ts`, `src/what-if/effort.ts` |
| `src/fix/java.ts` | 4 | `src/fix/registry.generated.ts` |
| `src/fix/kit/conformance.ts` | 4 | `src/commands/codemod.ts` |
| `src/fix/kubernetes.ts` | 4 | `src/fix/registry.generated.ts` |
| `src/fix/python.ts` | 4 | `src/fix/registry.generated.ts` |
| `src/fix/registry.generated.ts` | 4 | `src/effort.ts`, `src/fix-outcome-verification/targets.ts`, `src/fix/action-inputs.ts`, `src/fix/index.ts` |
| `src/fix/runtime-pins.ts` | 4 | `src/fix/codemods/shared/setup-runtime.ts`, `src/fix/registry.generated.ts`, `src/what-if/effort.ts` |
| `src/fix/runtime-upgrade.ts` | 4 | `src/action-fix-pr.ts`, `src/runtime-upgrade-pr.ts`, `src/upgrade/direct.ts` |
| `src/fix/transitive.ts` | 4 | `src/upgrade/direct.ts` |
| `src/fix/verify.ts` | 4 | `src/receipt.ts` |
| `src/fleet-policy/compliance.ts` | 3 | `src/fleet/index.ts` |
| `src/github-action.ts` | 4 | `src/index.ts` |
| `src/github-action/ci.ts` | 4 | `src/action.ts` |
| `src/image-scan/index.ts` | 3 | `src/commands/runtime.ts` |
| `src/lineage/index.ts` | 2 | `src/fleet/index.ts` |
| `src/lineage/inputs.ts` | 2 | `src/fleet/index.ts` |
| `src/mcp/output-schema.ts` | 4 | `src/mcp/limit.ts` |
| `src/migrate/prompt.ts` | 4 | `src/autopilot/plan.ts`, `src/autopilot/replay.ts` |
| `src/migrate/worktree.ts` | 4 | `src/agent-drivers/vendors.ts`, `src/commands/drivers.ts` |
| `src/migration-packet.ts` | 4 | `src/action-agent-review-details.ts`, `src/agent-tools.ts`, `src/autopilot/plan.ts`, `src/commands/runtime.ts`, `src/index.ts`, `src/what-if/target.ts` |
| `src/migration-prompt.ts` | 4 | `src/mcp.ts` |
| `src/plan-build.ts` | 3 | `src/autopilot/plan.ts` |
| `src/policy.ts` | 3 | `src/commands/runtime.ts` |
| `src/predicted/forecast.ts` | 3 | `src/commands/runtime.ts`, `src/forecast.ts`, `src/policy.ts` |
| `src/release-gate/inputs.ts` | 4 | `src/github-action/release-gate.ts` |
| `src/reporters.ts` | 3 | `src/commands/runtime.ts` |
| `src/reporters/shared.ts` | 2 | `src/mermaid.ts`, `src/reporters/sarif.ts` |
| `src/required-check-readiness/render.ts` | 4 | `src/commands/doctor.ts` |
| `src/rollup.ts` | 3 | `src/fleet/index.ts` |
| `src/sbom-scan.ts` | 3 | `src/commands/runtime.ts` |
| `src/scan-builtins.ts` | 3 | `src/autopilot/worktree.ts`, `src/fleet/index.ts`, `src/what-if/index.ts` |
| `src/scan-request.ts` | 4 | `src/github-action/scan.ts` |
| `src/scan-selectors.ts` | 3 | `src/commands/runtime.ts` |
| `src/source-usage.ts` | 2 | `src/detectors/android/index.ts`, `src/detectors/dart/index.ts`, `src/detectors/dotnet/index.ts`, `src/detectors/go/index.ts`, `src/detectors/java/index.ts`, `src/detectors/npm/index.ts`, `src/detectors/npm/rules.ts`, `src/detectors/npm/scripts.ts`, `src/detectors/php/index.ts`, `src/detectors/python/index.ts`, `src/detectors/ruby/index.ts`, `src/detectors/rust/index.ts`, `src/detectors/swift/index.ts`, `src/sdk.ts`, `src/upgrade/python-stdlib.ts` |
| `src/stack-context-local.ts` | 4 | `src/agent-hooks/session-start.ts` |
| `src/status-file.ts` | 3 | `src/commands/runtime.ts` |
| `src/test-runners/consumer.ts` | 4 | `src/autopilot/replay.ts`, `src/autopilot/test-command.ts` |
| `src/test-runners/detect.ts` | 4 | `src/autopilot/plan.ts`, `src/campaign/select.ts`, `src/doctor.ts` |
| `src/test-runners/docker.ts` | 4 | `src/agent-drivers/replay.ts` |
| `src/treemap.ts` | 3 | `src/reporters/html.ts` |
| `src/tui.ts` | 3 | `src/commands/runtime.ts` |
| `src/upgrade/index.ts` | 3 | `src/autopilot/plan.ts` |
| `src/upgrade/pep440.ts` | 3 | `src/forecast-tool/parse-python.ts` |
| `src/usage/masking.ts` | 2 | `src/detectors/npm/specifiers.ts` |
| `src/usage/python.ts` | 2 | `src/detectors/python/notebooks.ts` |
| `src/what-if/fleet.ts` | 3 | `src/fleet/index.ts` |
| `src/what-if/index.ts` | 3 | `src/fleet/index.ts` |

## Release and website

Outside the source waves, retain the prior release/tooling work for `tools/` (except the
scaffolder and website tools), `plugins/`, `integrations/`, `extensions/vscode/` and
the Rust release workflow. The release owner exercises packaged npm and crate installs on
Linux, macOS and Windows. Keep JavaScript host shims for Backstage and VS Code.
Alphas use npm `next` only. Require maintainer approval for publishing and the TypeScript cutover.

Keep the website builder and deploy in TypeScript. Set aside these files.

- `tools/build-dashboard-data.ts`, `tools/dashboard-accuracy.ts`, `tools/build-forecast-island.ts`
- `tools/build-campaign-demo.ts`, `tools/build-sitemap.ts`, `tools/site-urls.ts`
- `tools/check-site-visual.ts`, `tools/build-llms-full.ts`
- `tools/state-of-eol/report.ts`, `tools/launch-readiness/site.ts`
- The website modes of `tools/coverage-matrix.ts` and `tools/launch-readiness.ts`, their transitive
  TypeScript dependencies and the website benchmark code.

At cutover, use the published TypeScript build for the site and preserve its required
campaign-board, campaign-document and forecast-data entry points. Keep `pages.yml` deployed.
The Rust release gate includes the full 585-case recorded CLI replay, written files and
Git state, on the pinned Ebb dataset.
